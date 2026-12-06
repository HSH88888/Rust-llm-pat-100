/*!
 * 러스트 펫 120 — Three.js 3D 로봇 마을 (v1.3.0 · 경제 순환)
 *
 * · 12마리 로봇을 실제 3D 지오메트리로 조립한다(마을 10 + 트랙 심판 + 상점 상인).
 * · 넓은 대지: 가운데 마을(집 10채·공원·분수·놀이터), **왼쪽 타원 트랙**, **오른쪽 상점**.
 * · 러스트 엔진(world.rs·econ.rs)이 내려준 스냅샷을 60fps 로 보간해 움직인다.
 *   트랙 내기가 열리면 두 주자가 트랙을 한 바퀴 돌고, 심판이 결승선에서 판정하며
 *   결과가 말풍선으로 뜬다. 관전 로봇의 응원 투자는 중계 로그에 남는다.
 * · 돈을 번 로봇은 상점에 걸어가 장비(운동화·터보칩·부스터)와 집 업그레이드를 산다.
 *   집은 1단계 오두막 → 2층집 → 정원집 → 저택까지 외형이 실제로 바뀐다.
 * · 로봇 머리 위에 이름·보유 금액이 떠 있고, 자산 패널(setHud)로 전원의 살림을 본다.
 * · 외부 파일·인터넷 없이 동작한다(음원 파일 0B, Web Audio 합성).
 */
(function () {
  'use strict';

  var T = window.THREE;
  var stage = document.getElementById('stage');
  var canvas = document.getElementById('gl');
  var soundBtn = document.getElementById('sound');
  var errEl = document.getElementById('err');

  function fail(msg) {
    if (errEl) {
      errEl.hidden = false;
      errEl.textContent = msg;
    }
  }

  if (!T) {
    fail('three.js 를 불러오지 못했어요.');
    return;
  }

  var renderer;
  try {
    renderer = new T.WebGLRenderer({
      canvas: canvas,
      antialias: true,
      alpha: false,
      powerPreference: 'high-performance'
    });
  } catch (e) {
    fail('이 기기에서 WebGL 을 열지 못했어요.');
    return;
  }
  renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = T.PCFSoftShadowMap;

  var scene = new T.Scene();
  var BG = new T.Color(0xf4e3c4);
  scene.background = BG;
  scene.fog = new T.Fog(0xf2ddba, 46, 110);

  var camera = new T.PerspectiveCamera(42.5, 1, 0.1, 260);
  camera.position.set(0.2, 4.3, 12.0);

  // 따뜻한 배경 그라데이션 — 위는 크림, 아래는 살짝 깊은 모래색
  (function backdrop() {
    var c = document.createElement('canvas');
    c.width = 8;
    c.height = 256;
    var g = c.getContext('2d');
    var gr = g.createLinearGradient(0, 0, 0, 256);
    gr.addColorStop(0, '#fffaf1');
    gr.addColorStop(0.34, '#fdf2dd');
    gr.addColorStop(0.64, '#f7e5c5');
    gr.addColorStop(1, '#eed3a9');
    g.fillStyle = gr;
    g.fillRect(0, 0, 8, 256);
    var tex = new T.CanvasTexture(c);
    var dome = new T.Mesh(
      new T.SphereGeometry(120, 32, 20),
      new T.MeshBasicMaterial({ map: tex, side: T.BackSide, fog: false })
    );
    scene.add(dome);
  })();

  // ---------------------------------------------------------------- 조명
  // 시안(DESIGN-NOTES)과 같은 조도 — sRGB 인코딩·톤매핑 없이 있는 그대로.
  var hemi = new T.HemisphereLight(0xfff1d8, 0x6d5a4c, 0.5);
  scene.add(hemi);
  var key = new T.DirectionalLight(0xfff4de, 1.0);
  key.position.set(15, 25, 13);
  key.castShadow = true;
  key.shadow.mapSize.set(2048, 2048);
  key.shadow.camera.left = -16;
  key.shadow.camera.right = 16;
  key.shadow.camera.top = 16;
  key.shadow.camera.bottom = -16;
  key.shadow.camera.near = 1;
  key.shadow.camera.far = 70;
  key.shadow.bias = -0.0008;
  key.shadow.radius = 2.5;
  scene.add(key);
  var fill = new T.DirectionalLight(0xbdd2ff, 0.26);
  fill.position.set(-14, 11, -9);
  scene.add(fill);
  var warm = new T.DirectionalLight(0xffc07a, 0.2);
  warm.position.set(-5, 7, -18);
  scene.add(warm);
  var glowLight = new T.PointLight(0xffd27a, 0.5, 14);
  glowLight.position.set(0, 2.4, 4.0);
  scene.add(glowLight);

  // ---------------------------------------------------------------- 작은 도구들
  function clamp(v, lo, hi) { return v < lo ? lo : (v > hi ? hi : v); }
  function lerp(a, b, t) { return a + (b - a) * t; }
  function approach(cur, target, rate, dt) {
    return cur + (target - cur) * clamp(1 - Math.exp(-rate * dt), 0, 1);
  }
  function wrapAngle(a) {
    while (a > Math.PI) a -= Math.PI * 2;
    while (a < -Math.PI) a += Math.PI * 2;
    return a;
  }
  function css(rgb) {
    if (!rgb) return '#ffc48c';
    if (rgb.isColor) {
      return 'rgb(' + Math.round(rgb.r * 255) + ',' + Math.round(rgb.g * 255) + ',' + Math.round(rgb.b * 255) + ')';
    }
    if (rgb.length < 3) return '#ffc48c';
    return 'rgb(' + Math.round(rgb[0]) + ',' + Math.round(rgb[1]) + ',' + Math.round(rgb[2]) + ')';
  }
  function shade(rgb, f) {
    var r = clamp((rgb && rgb[0] || 255) * f, 0, 255);
    var g = clamp((rgb && rgb[1] || 200) * f, 0, 255);
    var b = clamp((rgb && rgb[2] || 150) * f, 0, 255);
    return new T.Color(r / 255, g / 255, b / 255);
  }

  // ---------------------------------------------------------------- 기호 텍스처
  var glyphCache = {};
  function glyphTexture(kind, colorHex) {
    var key = kind + '|' + colorHex;
    if (glyphCache[key]) return glyphCache[key];
    var c = document.createElement('canvas');
    c.width = 128;
    c.height = 128;
    var g = c.getContext('2d');
    g.clearRect(0, 0, 128, 128);
    g.fillStyle = colorHex;
    g.strokeStyle = colorHex;
    g.shadowColor = colorHex;
    g.shadowBlur = 12;
    g.lineWidth = 9;
    g.lineCap = 'round';
    g.lineJoin = 'round';
    if (kind === 'heart') {
      g.beginPath();
      g.moveTo(64, 104);
      g.bezierCurveTo(20, 74, 24, 34, 50, 30);
      g.bezierCurveTo(60, 28, 64, 38, 64, 42);
      g.bezierCurveTo(64, 38, 68, 28, 78, 30);
      g.bezierCurveTo(104, 34, 108, 74, 64, 104);
      g.closePath();
      g.fill();
    } else if (kind === 'note') {
      g.beginPath();
      g.ellipse(50, 92, 22, 16, -0.4, 0, Math.PI * 2);
      g.fill();
      g.beginPath();
      g.moveTo(70, 90);
      g.lineTo(70, 28);
      g.lineTo(96, 40);
      g.lineTo(96, 58);
      g.lineTo(78, 50);
      g.lineTo(78, 90);
      g.stroke();
    } else if (kind === 'bolt') {
      g.beginPath();
      g.moveTo(74, 14);
      g.lineTo(38, 70);
      g.lineTo(60, 70);
      g.lineTo(52, 114);
      g.lineTo(92, 56);
      g.lineTo(68, 56);
      g.closePath();
      g.fill();
    } else if (kind === 'star' || kind === 'sparkle') {
      g.beginPath();
      g.moveTo(64, 12);
      g.quadraticCurveTo(70, 58, 116, 64);
      g.quadraticCurveTo(70, 70, 64, 116);
      g.quadraticCurveTo(58, 70, 12, 64);
      g.quadraticCurveTo(58, 58, 64, 12);
      g.closePath();
      g.fill();
    } else if (kind === 'cloud') {
      g.beginPath();
      g.arc(46, 66, 22, 0, Math.PI * 2);
      g.arc(72, 58, 26, 0, Math.PI * 2);
      g.arc(94, 70, 18, 0, Math.PI * 2);
      g.fill();
    } else if (kind === 'drop') {
      g.beginPath();
      g.moveTo(64, 20);
      g.bezierCurveTo(92, 60, 96, 78, 96, 88);
      g.arc(64, 88, 32, 0, Math.PI, false);
      g.bezierCurveTo(32, 78, 36, 60, 64, 20);
      g.closePath();
      g.fill();
    } else if (kind === 'anger') {
      g.beginPath();
      g.moveTo(64, 22);
      g.lineTo(76, 54);
      g.lineTo(108, 54);
      g.lineTo(82, 74);
      g.lineTo(92, 108);
      g.lineTo(64, 86);
      g.lineTo(36, 108);
      g.lineTo(46, 74);
      g.lineTo(20, 54);
      g.lineTo(52, 54);
      g.closePath();
      g.fill();
    } else if (kind === 'zzz') {
      g.font = 'bold 74px Georgia, serif';
      g.textAlign = 'center';
      g.textBaseline = 'middle';
      g.fillText('z', 44, 84);
      g.font = 'bold 50px Georgia, serif';
      g.fillText('z', 86, 50);
      g.font = 'bold 34px Georgia, serif';
      g.fillText('z', 108, 24);
    } else {
      // ?, !, ~ — 글꼴이 있는 문자만 쓴다.
      g.font = 'bold 92px Georgia, serif';
      g.textAlign = 'center';
      g.textBaseline = 'middle';
      g.fillText(kind === 'question' ? '?' : (kind === 'alert' ? '!' : kind), 64, 66);
    }
    var tex = new T.CanvasTexture(c);
    glyphCache[key] = tex;
    return tex;
  }

  var GLYPH_BY_EFFECT = {
    heart: 'heart', note: 'note', question: 'question', bolt: 'bolt', zzz: 'zzz',
    sparkle: 'sparkle', star: 'star', drop: 'drop', anger: 'anger', cloud: 'cloud',
    exclaim: 'alert', dots: '~', food: 'note', steam: '~', none: 'note'
  };
  var SIGNAL_GLYPH = {
    '♪': 'note', '♥': 'heart', '?': 'question', '!': 'alert', '⚡': 'bolt',
    '✨': 'sparkle', '~': '~', 'z': 'zzz'
  };

  // ---------------------------------------------------------------- 로봇
  var geoCache = {};
  function roundedBoxGeo(w, h, d, r) {
    var key = [w, h, d, r].join('/');
    if (geoCache[key]) return geoCache[key];
    var shape = new T.Shape();
    var x = -w / 2;
    var y = -h / 2;
    shape.moveTo(x + r, y);
    shape.lineTo(x + w - r, y);
    shape.quadraticCurveTo(x + w, y, x + w, y + r);
    shape.lineTo(x + w, y + h - r);
    shape.quadraticCurveTo(x + w, y + h, x + w - r, y + h);
    shape.lineTo(x + r, y + h);
    shape.quadraticCurveTo(x, y + h, x, y + h - r);
    shape.lineTo(x, y + r);
    shape.quadraticCurveTo(x, y, x + r, y);
    var geo = new T.ExtrudeGeometry(shape, {
      depth: Math.max(0.01, d - 0.02),
      bevelEnabled: true,
      bevelSize: 0.012,
      bevelThickness: 0.012,
      bevelSegments: 2,
      curveSegments: 4
    });
    geo.translate(0, 0, -(d - 0.02) / 2);
    geo.computeVertexNormals();
    geoCache[key] = geo;
    return geo;
  }
  function boxGeo(w, h, d) {
    var key = 'b' + w + '/' + h + '/' + d;
    if (!geoCache[key]) geoCache[key] = new T.BoxGeometry(w, h, d);
    return geoCache[key];
  }
  function cylGeo(rt, rb, h, seg) {
    var key = 'c' + rt + '/' + rb + '/' + h + '/' + seg;
    if (!geoCache[key]) geoCache[key] = new T.CylinderGeometry(rt, rb, h, seg || 14);
    return geoCache[key];
  }
  function sphereGeo(r) {
    var key = 's' + r;
    if (!geoCache[key]) geoCache[key] = new T.SphereGeometry(r, 12, 10);
    return geoCache[key];
  }

  var shadowTex = (function () {
    var c = document.createElement('canvas');
    c.width = 128;
    c.height = 128;
    var g = c.getContext('2d');
    var grad = g.createRadialGradient(64, 64, 4, 64, 64, 62);
    grad.addColorStop(0, 'rgba(48,30,20,0.92)');
    grad.addColorStop(0.55, 'rgba(48,30,20,0.45)');
    grad.addColorStop(1, 'rgba(48,30,20,0)');
    g.fillStyle = grad;
    g.fillRect(0, 0, 128, 128);
    return new T.CanvasTexture(c);
  })();

  function LensCanvas() {
    this.canvas = document.createElement('canvas');
    this.canvas.width = 128;
    this.canvas.height = 128;
    this.ctx = this.canvas.getContext('2d');
    this.tex = new T.CanvasTexture(this.canvas);
  }
  LensCanvas.prototype.draw = function (eye, colorHex) {
    var g = this.ctx;
    g.clearRect(0, 0, 128, 128);
    g.fillStyle = colorHex;
    g.strokeStyle = colorHex;
    g.shadowColor = colorHex;
    g.shadowBlur = 18;
    g.lineWidth = 9;
    g.lineCap = 'round';
    g.lineJoin = 'round';
    var cx = 64;
    var cy = 64;
    switch (eye) {
      case 'happy_arc':
      case 'crescent':
        g.beginPath();
        g.arc(cx, cy + 8, 34, Math.PI * 1.12, Math.PI * 1.88);
        g.stroke();
        break;
      case 'closed':
        g.beginPath();
        g.moveTo(cx - 32, cy);
        g.lineTo(cx + 32, cy);
        g.stroke();
        break;
      case 'wink':
        g.beginPath();
        g.arc(cx - 6, cy + 4, 30, Math.PI * 1.1, Math.PI * 1.9);
        g.stroke();
        g.beginPath();
        g.arc(cx + 18, cy + 6, 7, 0, Math.PI * 2);
        g.fill();
        break;
      case 'wide':
        g.beginPath();
        g.arc(cx, cy, 40, 0, Math.PI * 2);
        g.stroke();
        g.beginPath();
        g.arc(cx, cy, 16, 0, Math.PI * 2);
        g.fill();
        break;
      case 'half':
        g.beginPath();
        g.arc(cx, cy + 10, 30, Math.PI, Math.PI * 2);
        g.fill();
        break;
      case 'squint':
        g.beginPath();
        g.moveTo(cx - 32, cy - 10);
        g.lineTo(cx + 30, cy + 2);
        g.stroke();
        break;
      case 'cross':
        g.beginPath();
        g.moveTo(cx - 26, cy - 26);
        g.lineTo(cx + 26, cy + 26);
        g.moveTo(cx + 26, cy - 26);
        g.lineTo(cx - 26, cy + 26);
        g.stroke();
        break;
      case 'spiral':
        g.beginPath();
        for (var i = 0; i < 90; i++) {
          var a = i * 0.32;
          var r = 2 + i * 0.32;
          var px = cx + Math.cos(a) * r;
          var py = cy + Math.sin(a) * r;
          if (i === 0) g.moveTo(px, py); else g.lineTo(px, py);
        }
        g.stroke();
        break;
      case 'star':
        g.beginPath();
        for (var k = 0; k < 10; k++) {
          var ang = -Math.PI / 2 + k * Math.PI / 5;
          var rad = k % 2 === 0 ? 40 : 16;
          var sx = cx + Math.cos(ang) * rad;
          var sy = cy + Math.sin(ang) * rad;
          if (k === 0) g.moveTo(sx, sy); else g.lineTo(sx, sy);
        }
        g.closePath();
        g.fill();
        break;
      case 'heart':
        g.beginPath();
        g.moveTo(cx, cy + 30);
        g.bezierCurveTo(cx - 44, cy + 2, cx - 30, cy - 34, cx - 10, cy - 24);
        g.bezierCurveTo(cx - 2, cy - 20, cx, cy - 12, cx, cy - 8);
        g.bezierCurveTo(cx, cy - 12, cx + 2, cy - 20, cx + 10, cy - 24);
        g.bezierCurveTo(cx + 30, cy - 34, cx + 44, cy + 2, cx, cy + 30);
        g.closePath();
        g.fill();
        break;
      case 'tear':
        g.beginPath();
        g.arc(cx, cy - 4, 24, 0, Math.PI * 2);
        g.fill();
        g.beginPath();
        g.moveTo(cx + 26, cy + 16);
        g.bezierCurveTo(cx + 40, cy + 34, cx + 38, cy + 44, cx + 26, cy + 44);
        g.bezierCurveTo(cx + 14, cy + 44, cx + 12, cy + 34, cx + 26, cy + 16);
        g.fill();
        break;
      case 'dot':
        g.beginPath();
        g.arc(cx, cy, 14, 0, Math.PI * 2);
        g.fill();
        break;
      case 'sparkle':
        g.beginPath();
        g.arc(cx, cy, 18, 0, Math.PI * 2);
        g.fill();
        g.beginPath();
        g.moveTo(cx, cy - 44);
        g.lineTo(cx + 7, cy - 24);
        g.lineTo(cx, cy - 18);
        g.lineTo(cx - 7, cy - 24);
        g.closePath();
        g.fill();
        break;
      default:
        g.beginPath();
        g.arc(cx, cy, 26, 0, Math.PI * 2);
        g.fill();
        g.beginPath();
        g.arc(cx + 9, cy - 9, 8, 0, Math.PI * 2);
        g.fillStyle = '#ffffff';
        g.shadowBlur = 0;
        g.fill();
        break;
    }
    this.tex.needsUpdate = true;
  };

  // ---------------------------------------------------------------- 마을 배치
  // 러스트 엔진(world.rs·econ.rs)과 같은 좌표 — 집 10채·공원·놀이터·트랙·상점이 이 자리에 산다.
  var WORLD_R = 11.3;        // 마을 원 반지름
  var HOUSE_R = 9.4;         // 집 10채 반지름 (18° + 36°×i)
  var PARK_R = 4.55;         // 가운데 공원 잔디 반지름
  var PG_ANGLE = 0.05;       // 놀이터 방향(마을 정면)
  var PG_R = 5.6;            // 놀이터 중심 반지름
  var PG_X = Math.sin(PG_ANGLE) * PG_R;
  var PG_Z = Math.cos(PG_ANGLE) * PG_R;
  // 대지 — 마을 원 + 왼쪽 트랙 + 오른쪽 상점을 모두 담는 둥근 사각형
  var GROUND_X = 22.5;
  var GROUND_Z = 12.0;
  var GROUND_CORNER = 6.0;
  // 왼쪽 타원 트랙 (econ.rs 와 같은 값)
  var TRACK_CX = -16.2;
  var TRACK_CZ = 0.0;
  var TRACK_AX = 4.9;
  var TRACK_AZ = 3.4;
  var LANE_X = 3.72;
  var LANE_Z = 2.28;
  var LANE_OFFSET = 0.34;
  // 오른쪽 상점
  var SHOP_CX = 15.6;
  var SHOP_CZ = 0.0;
  var houseAngles = [];
  var houses = [];

  // 로봇 10마리의 몸 색과 같은 순서 — 집 지붕도 주인 색을 쓴다.
  var PET_COLORS = [
    0xffacc4, 0xffa858, 0x7ac4fa, 0xdec29a, 0xb8b0e8,
    0x8cdcaa, 0x98a6c4, 0xff96b8, 0xacd6be, 0xf2ce9c
  ];

  function mat(color, o) {
    o = o || {};
    return new T.MeshStandardMaterial({
      color: color,
      roughness: o.rough !== undefined ? o.rough : 0.82,
      metalness: o.metal !== undefined ? o.metal : 0.05,
      emissive: o.emissive !== undefined ? o.emissive : 0x000000,
      emissiveIntensity: o.emissiveIntensity !== undefined ? o.emissiveIntensity : 1,
      transparent: !!o.transparent,
      opacity: o.opacity !== undefined ? o.opacity : 1,
      flatShading: !!o.flat,
      side: o.side || T.FrontSide
    });
  }

  function box(parent, w, h, d, color, x, y, z, o) {
    o = o || {};
    var m = new T.Mesh(boxGeo(w, h, d), o.material || mat(color, o));
    m.position.set(x, y, z);
    if (o.rx) m.rotation.x = o.rx;
    if (o.ry) m.rotation.y = o.ry;
    if (o.rz) m.rotation.z = o.rz;
    m.castShadow = !o.noShadow;
    m.receiveShadow = true;
    parent.add(m);
    return m;
  }
  function rbox(parent, w, h, d, r, color, x, y, z, o) {
    o = o || {};
    var m = new T.Mesh(roundedBoxGeo(w, h, d, r), o.material || mat(color, o));
    m.position.set(x, y, z);
    if (o.rx) m.rotation.x = o.rx;
    if (o.ry) m.rotation.y = o.ry;
    if (o.rz) m.rotation.z = o.rz;
    m.castShadow = true;
    m.receiveShadow = true;
    parent.add(m);
    return m;
  }
  function cyl(parent, rt, rb, h, color, x, y, z, o) {
    o = o || {};
    var m = new T.Mesh(cylGeo(rt, rb, h, o.seg || 18), o.material || mat(color, o));
    m.position.set(x, y, z);
    if (o.rx) m.rotation.x = o.rx;
    if (o.ry) m.rotation.y = o.ry;
    if (o.rz) m.rotation.z = o.rz;
    m.castShadow = !o.noShadow;
    m.receiveShadow = true;
    parent.add(m);
    return m;
  }
  function sph(parent, r, color, x, y, z, o) {
    o = o || {};
    var m = new T.Mesh(sphereGeo(r), o.material || mat(color, o));
    m.position.set(x, y, z);
    if (o.scaleY) m.scale.y = o.scaleY;
    m.castShadow = !o.noShadow;
    m.receiveShadow = true;
    parent.add(m);
    return m;
  }
  function dropShadow(parent, size, y) {
    var m = new T.Mesh(new T.PlaneGeometry(size, size),
      new T.MeshBasicMaterial({ color: 0xffffff, map: shadowTex, transparent: true, depthWrite: false, opacity: 0.7 }));
    m.rotation.x = -Math.PI / 2;
    m.position.y = (y === undefined ? 0.025 : y);
    parent.add(m);
    return m;
  }

  // ---------------------------------------------------------------- 땅
  var ground = new T.Group();
  scene.add(ground);

  /** 둥근 사각형 모양 — 대지·트랙·무대에 쓴다. */
  function roundRectShape(hx, hz, r) {
    var s = new T.Shape();
    s.moveTo(-hx + r, -hz);
    s.lineTo(hx - r, -hz);
    s.absarc(hx - r, -hz + r, r, -Math.PI / 2, 0, false);
    s.lineTo(hx, hz - r);
    s.absarc(hx - r, hz - r, r, 0, Math.PI / 2, false);
    s.lineTo(-hx + r, hz);
    s.absarc(-hx + r, hz - r, r, Math.PI / 2, Math.PI, false);
    s.lineTo(-hx, -hz + r);
    s.absarc(-hx + r, -hz + r, r, Math.PI, Math.PI * 1.5, false);
    return s;
  }

  /** 타원 고리 모양 — 트랙 주로·차선에 쓴다. */
  function ellipseRingShape(ax, az, width) {
    var s = new T.Shape();
    s.absellipse(0, 0, ax, az, 0, Math.PI * 2, false, 0);
    var hole = new T.Path();
    hole.absellipse(0, 0, Math.max(0.05, ax - width), Math.max(0.05, az - width), 0, Math.PI * 2, true, 0);
    s.holes.push(hole);
    return s;
  }

  /** 모양 지오메트리의 UV 를 월드 좌표 기준으로 다시 깐다(흙 텍스처가 늘어나지 않게). */
  function groundUv(geo, scale) {
    var pos = geo.attributes.position;
    var uv = new Float32Array(pos.count * 2);
    for (var i = 0; i < pos.count; i++) {
      uv[i * 2] = pos.getX(i) * scale;
      uv[i * 2 + 1] = pos.getY(i) * scale;
    }
    geo.setAttribute('uv', new T.BufferAttribute(uv, 2));
    return geo;
  }

  /** 마을·트랙·상점이 함께 쓰는 흙 텍스처(한 장으로 이어져 보이게). */
  var groundTex = (function () {
    var c = document.createElement('canvas');
    c.width = c.height = 512;
    var g = c.getContext('2d');
    g.fillStyle = '#e7cfa4';
    g.fillRect(0, 0, 512, 512);
    for (var i = 0; i < 2600; i++) {
      var x = Math.random() * 512;
      var y = Math.random() * 512;
      var r = 0.6 + Math.random() * 2.0;
      g.fillStyle = Math.random() < 0.5 ? 'rgba(197,166,117,0.34)' : 'rgba(255,247,226,0.34)';
      g.beginPath();
      g.arc(x, y, r, 0, 6.283);
      g.fill();
    }
    var tex = new T.CanvasTexture(c);
    tex.wrapS = tex.wrapT = T.RepeatWrapping;
    tex.repeat.set(1, 1);
    return tex;
  })();

  (function groundPlates() {

    // 마을 섬 — 가운데 원
    var plate = new T.Mesh(
      new T.CircleGeometry(WORLD_R, 96),
      new T.MeshStandardMaterial({ color: 0xe9cfa2, map: groundTex, roughness: 0.97, metalness: 0.02 })
    );
    plate.rotation.x = -Math.PI / 2;
    plate.receiveShadow = true;
    ground.add(plate);

    // 섬 가장자리 — 살짝 어두운 평평한 테두리(발끝이 사라지는 느낌)
    var rim = new T.Mesh(new T.RingGeometry(WORLD_R - 0.06, WORLD_R + 0.3, 96), mat(0xdcc197, { rough: 0.95 }));
    rim.rotation.x = -Math.PI / 2;
    rim.position.y = 0.006;
    rim.receiveShadow = true;
    ground.add(rim);

    // 마을 둘레 흙길 링
    var outerPath = new T.Mesh(new T.RingGeometry(WORLD_R - 1.25, WORLD_R - 0.5, 96), mat(0xe6cfa6, { rough: 0.95 }));
    outerPath.rotation.x = -Math.PI / 2;
    outerPath.position.y = 0.012;
    outerPath.receiveShadow = true;
    ground.add(outerPath);

    // 마을 → 트랙 · 마을 → 상점으로 이어지는 길
    [[-1, TRACK_CX + TRACK_AX - 0.2], [1, SHOP_CX - 3.4]].forEach(function (side) {
      var sign = side[0];
      var far = side[1];
      var near = sign * 10.1;
      var len = Math.abs(far - near);
      var p = new T.Mesh(groundUv(new T.PlaneGeometry(len, 2.8), 0.28), new T.MeshStandardMaterial({
        color: 0xe4c795, map: groundTex, roughness: 0.96, metalness: 0.02
      }));
      p.rotation.x = -Math.PI / 2;
      p.position.set((far + near) / 2, 0.011, 0);
      p.receiveShadow = true;
      ground.add(p);
    });
  })();

  // 공원 잔디
  (function parkLawn() {
    var lawn = new T.Mesh(new T.CircleGeometry(PARK_R, 80), mat(0x86c468, { rough: 0.95 }));
    lawn.rotation.x = -Math.PI / 2;
    lawn.position.y = 0.022;
    lawn.receiveShadow = true;
    ground.add(lawn);

    var edge = new T.Mesh(new T.TorusGeometry(PARK_R - 0.03, 0.06, 6, 100), mat(0x6fae57, { rough: 0.95 }));
    edge.rotation.x = Math.PI / 2;
    edge.position.y = 0.03;
    ground.add(edge);

    for (var i = 0; i < 18; i++) {
      var a = Math.random() * Math.PI * 2;
      var r = 0.9 + Math.random() * (PARK_R - 1.25);
      var tx = Math.sin(a) * r;
      var tz = Math.cos(a) * r;
      if (Math.hypot(tx - PG_X, tz - PG_Z) < 2.35) continue;
      var tuft = new T.Mesh(new T.ConeGeometry(0.05, 0.075, 5), mat(0x74b558, { rough: 1 }));
      tuft.position.set(tx, 0.035, tz);
      tuft.receiveShadow = true;
      ground.add(tuft);
    }
  })();

  // 분수 광장
  (function plaza() {
    var p = new T.Mesh(new T.RingGeometry(1.06, 1.72, 60), mat(0xecd9b6, { rough: 0.93 }));
    p.rotation.x = -Math.PI / 2;
    p.position.y = 0.024;
    p.receiveShadow = true;
    ground.add(p);
    var edge = new T.Mesh(new T.TorusGeometry(1.72, 0.035, 6, 72), mat(0xd6bd95, { rough: 0.9 }));
    edge.rotation.x = Math.PI / 2;
    edge.position.y = 0.03;
    ground.add(edge);
  })();

  // 공원 둘레 산책로 (놀이터 자리는 비워 둔다)
  (function ringWalk() {
    var gap = 0.5;
    var ring = new T.Mesh(
      new T.RingGeometry(PARK_R + 0.55, PARK_R + 1.2, 96, 1, PG_ANGLE + gap, Math.PI * 2 - gap * 2),
      mat(0xe6cfa6, { rough: 0.95 })
    );
    ring.rotation.x = -Math.PI / 2;
    ring.position.y = 0.015;
    ring.receiveShadow = true;
    ground.add(ring);

    for (var i = 0; i < 28; i++) {
      var a = PG_ANGLE + gap + (i / 28) * (Math.PI * 2 - gap * 2);
      [PARK_R + 0.52, PARK_R + 1.23].forEach(function (rr) {
        var st = new T.Mesh(cylGeo(0.045, 0.05, 0.035, 5), mat(0xf0e2c6));
        st.position.set(Math.sin(a) * rr, 0.02, Math.cos(a) * rr);
        ground.add(st);
      });
    }
  })();

  // 집으로 이어지는 산책로
  (function radialWalks() {
    for (var i = 0; i < 10; i++) {
      var a = (18 + i * 36) * Math.PI / 180;
      houseAngles.push(a);
      if (Math.abs(((a - PG_ANGLE + Math.PI * 3) % (Math.PI * 2)) - Math.PI) < 0.55) continue; // 놀이터 앞은 비움
      var inner = PARK_R + 1.18;
      var outer = HOUSE_R - 1.0;
      var len = outer - inner;
      var p = new T.Mesh(new T.PlaneGeometry(0.72, len), mat(0xe6cfa6, { rough: 0.95 }));
      p.rotation.x = -Math.PI / 2;
      p.rotation.z = -a;
      var mr = inner + len / 2;
      p.position.set(Math.sin(a) * mr, 0.015, Math.cos(a) * mr);
      p.receiveShadow = true;
      ground.add(p);
      for (var k = 0; k < 3; k++) {
        var rr = inner + 0.45 + k * (len - 0.9) / 2;
        [-0.45, 0.45].forEach(function (off) {
          var st = new T.Mesh(cylGeo(0.052, 0.055, 0.025, 6), mat(0xf0e2c6));
          st.position.set(Math.sin(a) * rr + Math.cos(a) * off, 0.018, Math.cos(a) * rr - Math.sin(a) * off);
          st.receiveShadow = true;
          ground.add(st);
        });
      }
    }
  })();

  // ---------------------------------------------------------------- 분수
  var fountain = new T.Group();
  scene.add(fountain);
  (function buildFountain() {
    var stone = mat(0xf2e8d5, { rough: 0.8 });
    var stoneDark = mat(0xd8c3a2, { rough: 0.86 });
    var waterMat = new T.MeshStandardMaterial({
      color: 0x9ed9e8, roughness: 0.14, metalness: 0.42, transparent: true, opacity: 0.9
    });

    cyl(fountain, 1.02, 1.06, 0.24, null, 0, 0.12, 0, { material: stone, seg: 44 });
    var rimT = new T.Mesh(new T.TorusGeometry(1.03, 0.075, 10, 48), stoneDark);
    rimT.rotation.x = Math.PI / 2;
    rimT.position.y = 0.245;
    rimT.castShadow = true;
    fountain.add(rimT);

    var water = new T.Mesh(new T.CircleGeometry(0.96, 44), waterMat);
    water.rotation.x = -Math.PI / 2;
    water.position.y = 0.25;
    fountain.add(water);
    fountain.userData.water = water;

    var ripples = [];
    for (var i = 0; i < 2; i++) {
      var rp = new T.Mesh(new T.TorusGeometry(0.45 + i * 0.3, 0.012, 6, 48),
        new T.MeshBasicMaterial({ color: 0xffffff, transparent: true, opacity: 0.5 }));
      rp.rotation.x = Math.PI / 2;
      rp.position.y = 0.255;
      fountain.add(rp);
      ripples.push(rp);
    }
    fountain.userData.ripples = ripples;

    cyl(fountain, 0.16, 0.24, 0.4, null, 0, 0.45, 0, { material: stoneDark, seg: 22 });
    cyl(fountain, 0.46, 0.3, 0.12, null, 0, 0.68, 0, { material: stone, seg: 30 });
    var bowlWater = new T.Mesh(new T.CircleGeometry(0.41, 30), waterMat);
    bowlWater.rotation.x = -Math.PI / 2;
    bowlWater.position.y = 0.745;
    fountain.add(bowlWater);

    cyl(fountain, 0.05, 0.06, 0.26, null, 0, 0.87, 0, { material: stoneDark, seg: 14 });
    var jet = new T.Mesh(cylGeo(0.02, 0.035, 0.36, 8),
      new T.MeshStandardMaterial({ color: 0xeffbff, roughness: 0.08, metalness: 0.35, transparent: true, opacity: 0.7 }));
    jet.position.y = 1.2;
    fountain.add(jet);
    fountain.userData.jet = jet;

    var drops = new T.Group();
    for (var d = 0; d < 16; d++) {
      var a = d / 16 * Math.PI * 2;
      var drop = new T.Mesh(sphereGeo(0.034), new T.MeshBasicMaterial({ color: 0xf2fdff, transparent: true, opacity: 0.9 }));
      drop.position.set(Math.cos(a) * (0.34 + (d % 2) * 0.06), 1.04 + (d % 3) * 0.06, Math.sin(a) * (0.34 + (d % 2) * 0.06));
      drops.add(drop);
    }
    fountain.add(drops);
    fountain.userData.drops = drops;
  })();

  // ---------------------------------------------------------------- 나무 · 벤치 · 가로등
  function makeTree(x, z, s) {
    var g = new T.Group();
    g.position.set(x, 0, z);
    g.scale.setScalar(s);
    var trunk = cyl(g, 0.075, 0.105, 0.68, 0x9a6a45, 0, 0.34, 0, { seg: 10, rough: 0.95 });
    trunk.rotation.z = 0.03;
    var leaf1 = mat(0x5fae5a, { flat: true, rough: 0.9 });
    var leaf2 = mat(0x4f9c4c, { flat: true, rough: 0.9 });
    var l1 = new T.Mesh(new T.IcosahedronGeometry(0.54, 0), leaf1);
    l1.position.set(0, 0.98, 0);
    l1.castShadow = true;
    g.add(l1);
    var l2 = new T.Mesh(new T.IcosahedronGeometry(0.4, 0), leaf2);
    l2.position.set(0.27, 0.8, 0.12);
    l2.castShadow = true;
    g.add(l2);
    var l3 = new T.Mesh(new T.IcosahedronGeometry(0.37, 0), leaf1);
    l3.position.set(-0.25, 0.82, -0.16);
    l3.castShadow = true;
    g.add(l3);
    dropShadow(g, 1.5, 0.026);
    scene.add(g);
    return g;
  }
  [
    [3.38, 0.4, 1.0], [-3.32, 0.58, 1.06], [2.52, -2.72, 0.94], [-2.48, -2.78, 0.9],
    [-1.62, 3.62, 1.0], [-0.62, -3.52, 0.96], [3.14, 2.2, 0.88], [-3.14, -1.92, 0.92],
    [7.55, 4.6, 1.12], [-7.4, 5.0, 1.05], [5.6, -6.4, 1.02], [-6.2, -6.0, 0.95],
    [8.6, -3.6, 1.0], [-9.0, -3.0, 0.9]
  ].forEach(function (p) { makeTree(p[0], p[1], p[2]); });

  function makeBench(x, z, ry) {
    var g = new T.Group();
    g.position.set(x, 0, z);
    g.rotation.y = ry;
    var wood = mat(0xc08a55, { rough: 0.88 });
    var wood2 = mat(0xa97745, { rough: 0.9 });
    var frame = mat(0x585049, { metal: 0.5, rough: 0.5 });
    rbox(g, 1.0, 0.07, 0.36, 0.02, null, 0, 0.42, 0, { material: wood });
    rbox(g, 0.98, 0.3, 0.06, 0.02, null, 0, 0.58, -0.16, { material: wood2, rx: -0.12 });
    [-0.4, 0.4].forEach(function (sx) {
      box(g, 0.06, 0.4, 0.32, null, sx, 0.2, 0, { material: frame });
      box(g, 0.05, 0.42, 0.05, null, sx, 0.62, -0.18, { material: frame, rx: -0.12 });
    });
    dropShadow(g, 1.4, 0.026);
    scene.add(g);
    return g;
  }
  [40, 140, 220, 320].forEach(function (deg) {
    var a = deg * Math.PI / 180;
    var r = PARK_R - 0.85;
    makeBench(Math.sin(a) * r, Math.cos(a) * r, a + Math.PI);
  });
  makeBench(Math.sin(1.12) * 6.3, Math.cos(1.12) * 6.3, 1.12 + Math.PI);
  makeBench(Math.sin(1.95) * 6.35, Math.cos(1.95) * 6.35, 1.95 + Math.PI);

  function makeLamp(x, z, h) {
    var g = new T.Group();
    g.position.set(x, 0, z);
    var pole = mat(0x6b5a49, { metal: 0.55, rough: 0.5 });
    cyl(g, 0.045, 0.06, h, null, 0, h / 2, 0, { material: pole, seg: 10 });
    cyl(g, 0.105, 0.135, 0.07, null, 0, 0.035, 0, { material: pole, seg: 12 });
    var globe = new T.Mesh(sphereGeo(0.15),
      new T.MeshStandardMaterial({ color: 0xfff0c8, emissive: 0xffc45e, emissiveIntensity: 1.25, roughness: 0.32 }));
    globe.position.y = h + 0.09;
    g.add(globe);
    var cap = new T.Mesh(new T.ConeGeometry(0.15, 0.1, 12), pole);
    cap.position.y = h + 0.25;
    cap.castShadow = true;
    g.add(cap);
    dropShadow(g, 0.75, 0.026);
    scene.add(g);
    return g;
  }
  for (var li = 0; li < 8; li++) {
    var la = (li / 8) * Math.PI * 2 + 0.2;
    if (Math.abs(((la - PG_ANGLE + Math.PI * 3) % (Math.PI * 2)) - Math.PI) < 0.55) continue;
    makeLamp(Math.sin(la) * (PARK_R + 1.98), Math.cos(la) * (PARK_R + 1.98), 1.55);
  }
  for (var lj = 0; lj < 5; lj++) {
    var lb = (lj / 5) * Math.PI * 2 + 0.55;
    makeLamp(Math.sin(lb) * 10.55, Math.cos(lb) * 10.55, 1.5);
  }

  // 공원 꽃밭
  (function flowers() {
    var colors = [0xff9db5, 0xffd166, 0xfff8f0, 0xc79bf0, 0xff8f6b];
    for (var i = 0; i < 18; i++) {
      var a = Math.random() * Math.PI * 2;
      var r = PARK_R - 0.3 - Math.random() * 1.1;
      if (r < 1.9) continue;
      var cx = Math.sin(a) * r;
      var cz = Math.cos(a) * r;
      if (Math.hypot(cx - PG_X, cz - PG_Z) < 2.3) continue;
      for (var k = 0; k < 3; k++) {
        var s = new T.Mesh(sphereGeo(0.036),
          new T.MeshStandardMaterial({ color: colors[(i + k) % colors.length], roughness: 0.8 }));
        s.position.set(cx + (Math.random() - 0.5) * 0.2, 0.065 + Math.random() * 0.03, cz + (Math.random() - 0.5) * 0.2);
        ground.add(s);
      }
    }
  })();

  // 마을 바깥 잔디 포기 · 자갈
  (function scatter() {
    for (var i = 0; i < 40; i++) {
      var a = Math.random() * Math.PI * 2;
      var r = 5.9 + Math.random() * 4.4;
      var x = Math.sin(a) * r;
      var z = Math.cos(a) * r;
      if (Math.hypot(x - PG_X, z - PG_Z) < 2.55) continue;
      if (Math.random() < 0.55) {
        var tuft = new T.Mesh(new T.ConeGeometry(0.045, 0.07, 5), mat(0x9dbb6c, { rough: 1 }));
        tuft.position.set(x, 0.035, z);
        ground.add(tuft);
      } else {
        var pebble = new T.Mesh(sphereGeo(0.055), mat(0xcdb795, { rough: 0.95 }));
        pebble.scale.y = 0.55;
        pebble.position.set(x, 0.02, z);
        ground.add(pebble);
      }
    }
  })();

  // ---------------------------------------------------------------- 놀이터
  var playground = new T.Group();
  playground.position.set(PG_X, 0, PG_Z);
  playground.rotation.y = PG_ANGLE + Math.PI;
  scene.add(playground);

  (function buildPlayground() {
    var sand = new T.Mesh(new T.CircleGeometry(2.06, 56), mat(0xf7e5bd, { rough: 0.98 }));
    sand.rotation.x = -Math.PI / 2;
    sand.position.y = 0.028;
    sand.receiveShadow = true;
    playground.add(sand);
    var sandEdge = new T.Mesh(new T.TorusGeometry(2.06, 0.06, 6, 64), mat(0xdfc398, { rough: 0.95 }));
    sandEdge.rotation.x = Math.PI / 2;
    sandEdge.position.y = 0.035;
    playground.add(sandEdge);

    // 알록달록 낮은 울타리 (공원 쪽 입구는 비움)
    var fenceColors = [0xff9d8a, 0xffd166, 0x8fd6b4, 0x9fc2f2, 0xc7a9ef];
    for (var i = 0; i < 24; i++) {
      var a = i / 24 * Math.PI * 2;
      if (Math.abs(((a + Math.PI * 3) % (Math.PI * 2)) - Math.PI) > Math.PI - 0.42) continue;
      var post = new T.Mesh(cylGeo(0.042, 0.05, 0.34, 8), mat(fenceColors[i % fenceColors.length], { rough: 0.7 }));
      post.position.set(Math.sin(a) * 2.08, 0.19, Math.cos(a) * 2.08);
      post.castShadow = true;
      playground.add(post);
      var cap = new T.Mesh(sphereGeo(0.055), mat(0xfff7e6, { rough: 0.7 }));
      cap.position.set(Math.sin(a) * 2.08, 0.37, Math.cos(a) * 2.08);
      playground.add(cap);
    }

    // ---- 미끄럼틀
    var slide = new T.Group();
    slide.position.set(-1.06, 0, -0.5);
    slide.rotation.y = 0.08;
    playground.add(slide);
    var red = mat(0xf07a63, { rough: 0.55, metal: 0.16 });
    var yellow = mat(0xffd166, { rough: 0.5, metal: 0.18 });
    var mint = mat(0x86d3b0, { rough: 0.55, metal: 0.1 });
    var cream = mat(0xfff3d8, { rough: 0.7 });

    [[-0.3, -0.3], [0.3, -0.3], [-0.3, 0.3], [0.3, 0.3]].forEach(function (p2) {
      box(slide, 0.075, 1.05, 0.075, null, p2[0], 0.525, p2[1], { material: red });
    });
    rbox(slide, 0.78, 0.08, 0.78, 0.03, null, 0, 1.06, 0, { material: mint });
    box(slide, 0.8, 0.06, 0.06, null, 0, 1.46, -0.34, { material: red });
    [-0.36, 0.36].forEach(function (sx) {
      box(slide, 0.06, 0.06, 0.68, null, sx, 1.46, 0, { material: red });
      box(slide, 0.05, 0.42, 0.05, null, sx, 1.27, -0.32, { material: red });
      box(slide, 0.05, 0.42, 0.05, null, sx, 1.27, 0.10, { material: red });
    });
    box(slide, 0.88, 0.05, 0.88, null, 0, 1.62, 0, { material: mat(0xff9d8a, { rough: 0.6 }) });
    box(slide, 0.9, 0.02, 0.9, null, 0, 1.585, 0, { material: cream });

    [-0.26, 0.26].forEach(function (sx) {
      box(slide, 0.06, 1.05, 0.06, null, sx, 0.52, -0.42, { material: red });
    });
    for (var st = 0; st < 4; st++) {
      box(slide, 0.56, 0.045, 0.12, null, 0, 0.2 + st * 0.24, -0.42, { material: cream });
    }

    var chuteLen = 1.5;
    var chuteAng = 0.64;
    rbox(slide, chuteLen, 0.07, 0.6, 0.03, null,
      0.38 + Math.cos(chuteAng) * chuteLen / 2, 1.02 - Math.sin(chuteAng) * chuteLen / 2, 0,
      { material: yellow, rz: -chuteAng });
    [-0.3, 0.3].forEach(function (sz) {
      rbox(slide, chuteLen, 0.13, 0.05, 0.02, null,
        0.38 + Math.cos(chuteAng) * chuteLen / 2, 1.09 - Math.sin(chuteAng) * chuteLen / 2, sz,
        { material: red, rz: -chuteAng });
    });
    cyl(slide, 0.3, 0.34, 0.08, null, 0.38 + Math.cos(chuteAng) * chuteLen, 0.05, 0,
      { material: mat(0xf7e2b8, { rough: 0.9 }), seg: 18 });
    dropShadow(slide, 2.4, 0.032);

    // ---- 시소
    var seesaw = new T.Group();
    seesaw.position.set(0.18, 0, -1.42);
    seesaw.rotation.y = -0.42;
    playground.add(seesaw);
    var blue = mat(0x7fb8f0, { rough: 0.55, metal: 0.18 });
    var fulcrum = new T.Mesh(cylGeo(0.13, 0.22, 0.32, 3), blue);
    fulcrum.rotation.y = Math.PI / 2;
    fulcrum.position.set(0, 0.16, 0);
    fulcrum.castShadow = true;
    seesaw.add(fulcrum);
    box(seesaw, 0.34, 0.05, 0.42, null, 0, 0.03, 0, { material: blue });
    var plank = new T.Mesh(boxGeo(1.9, 0.07, 0.26), yellow);
    plank.position.set(0, 0.38, 0);
    plank.rotation.z = 0.16;
    plank.castShadow = true;
    seesaw.add(plank);
    [-0.68, 0.68].forEach(function (sx, i2) {
      var seatTop = 0.38 - sx * 0.16;
      var pad = new T.Mesh(cylGeo(0.14, 0.14, 0.055, 14), mat(i2 === 0 ? 0xff9d8a : 0x8fd6b4, { rough: 0.6 }));
      pad.position.set(sx, seatTop + 0.04, 0);
      pad.rotation.z = 0.16;
      seesaw.add(pad);
      [-0.09, 0.09].forEach(function (off) {
        var handle = new T.Mesh(cylGeo(0.018, 0.018, 0.22, 6), mat(0x585049, { metal: 0.6 }));
        handle.position.set(sx + off, seatTop + 0.16, 0);
        seesaw.add(handle);
      });
      var grip = new T.Mesh(cylGeo(0.022, 0.022, 0.2, 6), mat(0xffd166, { rough: 0.55 }));
      grip.rotation.z = Math.PI / 2;
      grip.position.set(sx, seatTop + 0.27, 0);
      seesaw.add(grip);
    });
    dropShadow(seesaw, 2.1, 0.03);

    // ---- 회전판
    var merry = new T.Group();
    merry.position.set(1.12, 0, 0.62);
    playground.add(merry);
    cyl(merry, 0.6, 0.66, 0.14, null, 0, 0.1, 0, { material: mat(0xc7a9ef, { rough: 0.5, metal: 0.2 }), seg: 26 });
    cyl(merry, 0.68, 0.68, 0.045, null, 0, 0.19, 0, { material: mat(0xfff4dc, { rough: 0.5 }), seg: 26 });
    var spin = new T.Group();
    spin.position.y = 0.21;
    merry.add(spin);
    cyl(spin, 0.05, 0.06, 0.8, null, 0, 0.42, 0, { material: mat(0x8e7fb8, { metal: 0.5 }), seg: 10 });
    var canopyCols = [0xff9d8a, 0xfff3d8, 0xffd166, 0xfff3d8, 0x8fd6b4, 0xfff3d8];
    for (var cw = 0; cw < 6; cw++) {
      var wedge = new T.Mesh(
        new T.ConeGeometry(0.82, 0.3, 6, 1, false, cw / 6 * Math.PI * 2, Math.PI * 2 / 6),
        mat(canopyCols[cw], { rough: 0.55 })
      );
      wedge.position.y = 0.92;
      wedge.castShadow = true;
      spin.add(wedge);
    }
    var canopyRing = new T.Mesh(new T.TorusGeometry(0.5, 0.022, 6, 24), mat(0xffd166));
    canopyRing.rotation.x = Math.PI / 2;
    canopyRing.position.y = 0.78;
    spin.add(canopyRing);
    var top = new T.Mesh(sphereGeo(0.075), mat(0xffd166));
    top.position.y = 1.12;
    spin.add(top);
    for (var s2 = 0; s2 < 5; s2++) {
      var ang = s2 / 5 * Math.PI * 2;
      var bar = new T.Mesh(cylGeo(0.02, 0.02, 0.8, 6), mat(0xd8d0e4, { metal: 0.6 }));
      bar.position.set(Math.sin(ang) * 0.52, 0.4, Math.cos(ang) * 0.52);
      spin.add(bar);
      var seat = new T.Mesh(cylGeo(0.12, 0.1, 0.11, 12),
        mat([0xffd166, 0x8fd6b4, 0x9fc2f2, 0xff9d8a, 0xc7a9ef][s2], { rough: 0.6 }));
      seat.position.set(Math.sin(ang) * 0.52, 0.12, Math.cos(ang) * 0.52);
      seat.castShadow = true;
      spin.add(seat);
      var hop = new T.Mesh(sphereGeo(0.03), new T.MeshBasicMaterial({ color: 0xfff3cf }));
      hop.position.set(Math.sin(ang) * 0.64, 0.66, Math.cos(ang) * 0.64);
      spin.add(hop);
    }
    merry.userData.spin = spin;
    playground.userData.spin = spin;
    dropShadow(merry, 2.2, 0.03);

    // ---- 점프 발판 3개
    var padColors = [0xff8f6b, 0x7ecf9c, 0x86b6f2];
    [[-1.32, 0.98], [-1.62, 0.34], [-0.72, 1.4]].forEach(function (p2, i3) {
      var pad = new T.Group();
      pad.position.set(p2[0], 0, p2[1]);
      playground.add(pad);
      cyl(pad, 0.29, 0.32, 0.09, null, 0, 0.07, 0, { material: mat(padColors[i3], { rough: 0.55 }), seg: 22 });
      var topd = new T.Mesh(cylGeo(0.23, 0.23, 0.03, 22),
        new T.MeshStandardMaterial({ color: padColors[i3], roughness: 0.35, emissive: padColors[i3], emissiveIntensity: 0.28 }));
      topd.position.y = 0.125;
      pad.add(topd);
      var ring2 = new T.Mesh(new T.TorusGeometry(0.29, 0.016, 6, 26), new T.MeshBasicMaterial({ color: 0xfff6dd }));
      ring2.rotation.x = Math.PI / 2;
      ring2.position.y = 0.13;
      pad.add(ring2);
      var spring = new T.Mesh(cylGeo(0.06, 0.06, 0.05, 10), mat(0xb9b0c6, { metal: 0.6 }));
      spring.position.y = 0.03;
      pad.add(spring);
    });

    // ---- 모래 놀이 (작은 양동이 · 삽 · 공)
    var bucket = new T.Mesh(cylGeo(0.13, 0.1, 0.17, 12), mat(0x8fd6b4, { rough: 0.6 }));
    bucket.position.set(1.62, 0.12, -0.78);
    bucket.castShadow = true;
    playground.add(bucket);
    var spade = new T.Mesh(boxGeo(0.05, 0.02, 0.26), mat(0xffd166));
    spade.position.set(-0.28, 0.045, 1.62);
    spade.rotation.y = 0.6;
    playground.add(spade);
    var ball = new T.Mesh(sphereGeo(0.14), mat(0xff9d8a, { rough: 0.45 }));
    ball.position.set(0.62, 0.16, 1.55);
    ball.castShadow = true;
    playground.add(ball);
    var ballStripe = new T.Mesh(new T.TorusGeometry(0.12, 0.03, 6, 18), mat(0xfff4dc, { rough: 0.5 }));
    ballStripe.position.copy(ball.position);
    ballStripe.rotation.x = Math.PI / 2;
    playground.add(ballStripe);

    // 놀이터 옆 나무 (울타리 바깥)
    var smallTree = new T.Group();
    smallTree.position.set(2.05, 0, -1.85);
    cyl(smallTree, 0.06, 0.08, 0.5, 0x9a6a45, 0, 0.25, 0, { seg: 8 });
    var lf1 = new T.Mesh(new T.IcosahedronGeometry(0.36, 0), mat(0x5fae5a, { flat: true }));
    lf1.position.y = 0.68;
    lf1.castShadow = true;
    smallTree.add(lf1);
    var lf2 = new T.Mesh(new T.IcosahedronGeometry(0.26, 0), mat(0x4f9c4c, { flat: true }));
    lf2.position.set(0.2, 0.56, 0.1);
    lf2.castShadow = true;
    smallTree.add(lf2);
    playground.add(smallTree);
    dropShadow(smallTree, 1.1, 0.03);
  })();

  // ---------------------------------------------------------------- 개인 보금자리 10채
  // 집은 살림에 따라 1단계 오두막 → 2층집 → 정원집 → 저택까지 외형이 실제로 바뀐다.
  var houseGroup = new T.Group();
  scene.add(houseGroup);

  function disposeTree(obj) {
    obj.traverse(function (o) {
      if (o.geometry) o.geometry.dispose();
      if (o.material) {
        if (o.material.map) o.material.map.dispose();
        o.material.dispose();
      }
    });
  }

  function buildHouse(i, colorHex, tier) {
    var a = houseAngles[i];
    var g = new T.Group();
    g.position.set(Math.sin(a) * HOUSE_R, 0, Math.cos(a) * HOUSE_R);
    g.lookAt(0, 0, 0);
    houseGroup.add(g);

    var owner = new T.Color(colorHex);
    var wall = owner.clone().lerp(new T.Color(0xfff8ec), 0.62);
    var roofCol = owner.clone().multiplyScalar(0.94);
    var doorCol = owner.clone().multiplyScalar(0.72);
    var trim = mat(0x6b5a49, { metal: 0.4, rough: 0.6 });
    var two = tier >= 2;
    var bodyW = two ? 1.42 : 1.18;
    var bodyH = two ? 1.0 : 0.8;
    var bodyD = two ? 1.34 : 1.1;
    var bodyY = 0.14 + bodyH / 2;
    var topY = 0.14 + bodyH;

    // 기단 + 앞 램프
    rbox(g, bodyW + 0.62, 0.14, bodyD + 0.56, 0.05, 0xe9d8b8, 0, 0.07, 0, { rough: 0.9 });
    rbox(g, 0.68, 0.05, 0.62, 0.02, 0xe2cda6, 0, 0.1, bodyD / 2 + 0.5, { rx: 0.22, rough: 0.9 });

    // 몸체 + 모서리 기둥
    rbox(g, bodyW, bodyH, bodyD, 0.09, null, 0, bodyY, 0, { material: mat(wall, { rough: 0.86 }) });
    [[-1, -1], [1, -1], [-1, 1], [1, 1]].forEach(function (c) {
      box(g, 0.09, bodyH, 0.09, null, c[0] * (bodyW / 2 - 0.05), bodyY, c[1] * (bodyD / 2 - 0.05),
        { material: mat(new T.Color(0xfffdf6), { rough: 0.8 }) });
    });

    // 2층 — 한 층을 더 얹고 창문·발코니 난간
    if (two) {
      rbox(g, bodyW - 0.16, 0.62, bodyD - 0.14, 0.07, null, 0, topY + 0.31, 0,
        { material: mat(wall.clone().lerp(new T.Color(0xffffff), 0.16), { rough: 0.88 }) });
      [-0.32, 0.32].forEach(function (sx) {
        var upWin = new T.Mesh(new T.PlaneGeometry(0.2, 0.17), new T.MeshBasicMaterial({ color: 0xffe2a8 }));
        upWin.position.set(sx, topY + 0.34, bodyD / 2 - 0.06);
        g.add(upWin);
      });
      box(g, 0.54, 0.03, 0.04, null, 0, topY + 0.04, bodyD / 2 + 0.03, { material: trim });
    }

    var roofBase = two ? topY + 0.62 : topY;
    var roofR = two ? 1.12 : 0.96;
    var roofH = two ? 0.62 : 0.48;
    var roof = new T.Mesh(new T.ConeGeometry(roofR, roofH, 4), mat(roofCol, { rough: 0.6, metal: 0.08 }));
    roof.rotation.y = Math.PI / 4;
    roof.position.y = roofBase + roofH / 2 + 0.02;
    roof.castShadow = true;
    roof.receiveShadow = true;
    g.add(roof);
    box(g, bodyW + 0.2, 0.08, bodyD + 0.2, null, 0, roofBase + 0.01, 0,
      { material: mat(owner.clone().multiplyScalar(0.8), { rough: 0.68 }) });
    sph(g, 0.075, null, 0, roofBase + roofH + 0.06, 0,
      { material: mat(new T.Color(0xfff0c8), { rough: 0.4, metal: 0.3 }) });

    // 출입구 (아치 + 문 + 불빛)
    rbox(g, 0.5, 0.6, 0.07, 0.06, null, 0, 0.42, bodyD / 2 + 0.01, { material: mat(doorCol, { rough: 0.55 }) });
    var arch = new T.Mesh(new T.CircleGeometry(0.25, 18, 0, Math.PI), mat(doorCol, { rough: 0.55 }));
    arch.position.set(0, 0.72, bodyD / 2 + 0.02);
    g.add(arch);
    var doorGlow = new T.Mesh(new T.PlaneGeometry(0.32, 0.34),
      new T.MeshBasicMaterial({ color: 0xffe6b4, transparent: true, opacity: 0.35 }));
    doorGlow.position.set(0, 0.52, bodyD / 2 + 0.05);
    g.add(doorGlow);
    sph(g, 0.022, null, 0.14, 0.45, bodyD / 2 + 0.06,
      { material: mat(0xffe9b8, { metal: 0.6, rough: 0.4 }) });

    // 1층 창문 2개 (따뜻한 불빛)
    var winY = 0.14 + bodyH * 0.64;
    [-0.44, 0.44].forEach(function (sx) {
      rbox(g, 0.3, 0.26, 0.05, 0.03, null, sx, winY, bodyD / 2 - 0.02,
        { material: mat(0x4a4256, { rough: 0.4, metal: 0.3 }) });
      var win = new T.Mesh(new T.PlaneGeometry(0.22, 0.18), new T.MeshBasicMaterial({ color: 0xffe2a8 }));
      win.position.set(sx, winY, bodyD / 2 + 0.01);
      g.add(win);
    });

    // 문 위 램프 — 집에 들어가 쉬면 은은하게 켜진다.
    box(g, 0.05, 0.05, 0.17, null, 0, topY - 0.12, bodyD / 2 + 0.06, { material: trim });
    var lampMat = new T.MeshStandardMaterial({
      color: 0xfff4d5, emissive: colorHex, emissiveIntensity: 0.7, roughness: 0.35
    });
    var lamp = new T.Mesh(sphereGeo(0.065), lampMat);
    lamp.position.set(0, topY - 0.16, bodyD / 2 + 0.16);
    g.add(lamp);
    var halo = new T.Mesh(sphereGeo(0.2), new T.MeshBasicMaterial({
      color: colorHex, transparent: true, opacity: 0, depthWrite: false, blending: T.AdditiveBlending
    }));
    halo.position.copy(lamp.position);
    g.add(halo);

    // 화분 + 덤불
    [[-0.76, bodyD / 2 + 0.28], [0.8, bodyD / 2 + 0.3]].forEach(function (p) {
      var pot = new T.Mesh(cylGeo(0.11, 0.085, 0.14, 10), mat(0xd9b28a, { rough: 0.85 }));
      pot.position.set(p[0], 0.21, p[1]);
      pot.castShadow = true;
      g.add(pot);
      var bush = new T.Mesh(new T.IcosahedronGeometry(0.15, 0), mat(0x6fb85f, { flat: true }));
      bush.position.set(p[0], 0.34, p[1]);
      bush.castShadow = true;
      g.add(bush);
    });

    // 텃밭 — 2단계부터
    if (two) {
      var garden = new T.Group();
      garden.position.set(-0.98, 0, -0.1);
      g.add(garden);
      rbox(garden, 0.46, 0.1, 0.9, 0.03, 0x9c7148, 0, 0.05, 0, { rough: 0.95 });
      for (var r2 = 0; r2 < 3; r2++) {
        for (var c2 = 0; c2 < 3; c2++) {
          var leaf = new T.Mesh(sphereGeo(0.055), mat(0x74bd5c, { rough: 0.9 }));
          leaf.position.set(-0.12 + r2 * 0.12, 0.12, -0.28 + c2 * 0.28);
          garden.add(leaf);
        }
      }
    }

    // 우편함 + 현관 타일 + 조약돌
    box(g, 0.14, 0.2, 0.14, null, 0.86, 0.24, bodyD / 2 + 0.42, { material: mat(roofCol, { rough: 0.6 }) });
    box(g, 0.16, 0.03, 0.16, null, 0.86, 0.35, bodyD / 2 + 0.42, { material: mat(0xfff4dc, { rough: 0.6 }) });
    var porch = new T.Mesh(new T.CircleGeometry(0.66, 22), mat(0xe9d8b8, { rough: 0.95 }));
    porch.rotation.x = -Math.PI / 2;
    porch.position.set(0, 0.022, bodyD / 2 + 0.72);
    porch.receiveShadow = true;
    g.add(porch);

    // 3단계 — 정원 울타리 · 가로등 · 지붕 전구
    if (tier >= 3) {
      var fenceMat = mat(0xf8efdb, { rough: 0.9 });
      for (var k = -3; k <= 3; k++) {
        box(g, 0.05, 0.24, 0.05, null, k * 0.3, 0.12, bodyD / 2 + 1.05, { material: fenceMat });
      }
      box(g, 2.1, 0.035, 0.04, null, 0, 0.2, bodyD / 2 + 1.05, { material: fenceMat });
      [-1, 1].forEach(function (sx) {
        cyl(g, 0.028, 0.04, 0.62, 0x6b5a49, sx * 0.92, 0.31, bodyD / 2 + 0.62, { seg: 8 });
        var bulb = new T.Mesh(sphereGeo(0.062), new T.MeshStandardMaterial({
          color: 0xfff6dc, emissive: 0xffd58a, emissiveIntensity: 1.8, roughness: 0.4
        }));
        bulb.position.set(sx * 0.92, 0.66, bodyD / 2 + 0.62);
        g.add(bulb);
      });
      for (var b = 0; b < 12; b++) {
        var ang = (b / 12) * Math.PI * 2;
        var light = new T.Mesh(sphereGeo(0.028), new T.MeshBasicMaterial({ color: 0xffe9a8 }));
        light.position.set(Math.cos(ang) * (roofR + 0.02), roofBase + 0.06, Math.sin(ang) * (roofR + 0.02));
        g.add(light);
      }
    }

    // 4단계 — 저택: 양옆 날개 · 현관 기둥 · 금색 띠
    if (tier >= 4) {
      [-1, 1].forEach(function (sx) {
        rbox(g, 0.66, bodyH * 0.92, bodyD * 0.94, 0.06, null, sx * (bodyW / 2 + 0.3), 0.14 + bodyH * 0.46, 0,
          { material: mat(wall.clone().multiplyScalar(0.99), { rough: 0.86 }) });
        var wingRoof = new T.Mesh(new T.ConeGeometry(0.52, 0.34, 4), mat(roofCol, { rough: 0.6 }));
        wingRoof.rotation.y = Math.PI / 4;
        wingRoof.position.set(sx * (bodyW / 2 + 0.3), 0.14 + bodyH * 0.92 + 0.2, 0);
        wingRoof.castShadow = true;
        g.add(wingRoof);
      });
      [-0.42, -0.14, 0.14, 0.42].forEach(function (sx) {
        cyl(g, 0.055, 0.062, 0.74, 0xfdf6e6, sx, 0.51, bodyD / 2 + 0.34, { seg: 10 });
      });
      box(g, 1.18, 0.06, 0.76, null, 0, 0.88, bodyD / 2 + 0.34,
        { material: mat(0xffe9a8, { metal: 0.65, rough: 0.32 }) });
      box(g, bodyW + 0.24, 0.05, bodyD + 0.24, null, 0, topY + 0.02, 0,
        { material: mat(0xffe9a8, { metal: 0.6, rough: 0.35 }) });
    }

    dropShadow(g, two ? 3.6 : 3.0, 0.028);
    return { group: g, lampMat: lampMat, halo: halo, doorGlow: doorGlow, roof: roof };
  }

  /** 집 한 채 — 단계가 바뀌면 그 자리에서 다시 짓는다. */
  function makeHouse(i, colorHex) {
    var slot = { color: colorHex, tier: 0, group: null, lampMat: null, halo: null, doorGlow: null };
    slot.setTier = function (tier) {
      tier = Math.max(1, Math.min(4, tier | 0));
      if (tier === slot.tier) return;
      if (slot.group) {
        houseGroup.remove(slot.group);
        disposeTree(slot.group);
      }
      var built = buildHouse(i, colorHex, tier);
      slot.group = built.group;
      slot.lampMat = built.lampMat;
      slot.halo = built.halo;
      slot.doorGlow = built.doorGlow;
      slot.tier = tier;
    };
    slot.setTier(1);
    return slot;
  }

  for (var hi = 0; hi < 10; hi++) houses.push(makeHouse(hi, PET_COLORS[hi]));

  // ---------------------------------------------------------------- 글자 텍스처 (머리 위 이름·말풍선·간판)
  /** 캔버스 글자 → Three 텍스처. 한국어는 기기 기본 폰트로 그린다. */
  function textTexture(text, o) {
    o = o || {};
    var w = o.w || 512;
    var h = o.h || 128;
    var c = document.createElement('canvas');
    c.width = w;
    c.height = h;
    var g = c.getContext('2d');
    if (o.bg) {
      g.fillStyle = o.bg;
      var r = o.radius === undefined ? 26 : o.radius;
      g.beginPath();
      g.moveTo(r, 4);
      g.lineTo(w - r, 4);
      g.quadraticCurveTo(w - 4, 4, w - 4, r);
      g.lineTo(w - 4, h - r);
      g.quadraticCurveTo(w - 4, h - 4, w - r, h - 4);
      g.lineTo(r, h - 4);
      g.quadraticCurveTo(4, h - 4, 4, h - r);
      g.lineTo(4, r);
      g.quadraticCurveTo(4, 4, r, 4);
      g.fill();
    }
    g.font = (o.weight || 'bold') + ' ' + (o.size || 44) + 'px "Noto Sans KR", Roboto, sans-serif';
    g.textAlign = 'center';
    g.textBaseline = 'middle';
    g.fillStyle = o.color || '#3a2e3c';
    g.fillText(text, w / 2, h / 2 + 2);
    var tex = new T.CanvasTexture(c);
    tex.minFilter = T.LinearFilter;
    return tex;
  }

  // ---------------------------------------------------------------- 왼쪽 트랙 (1:1 내기 · 심판)
  var trackGroup = new T.Group();
  scene.add(trackGroup);

  (function buildTrack() {
    // 다진 흙 마당
    var arenaShape = new T.Shape();
    arenaShape.absellipse(0, 0, TRACK_AX + 1.05, TRACK_AZ + 1.05, 0, Math.PI * 2, false, 0);
    var arena = new T.Mesh(groundUv(new T.ShapeGeometry(arenaShape, 80), 0.3), new T.MeshStandardMaterial({
      color: 0xf4e2bf, map: groundTex, roughness: 0.97, metalness: 0.02
    }));
    arena.rotation.x = -Math.PI / 2;
    arena.position.set(TRACK_CX, 0.02, TRACK_CZ);
    arena.receiveShadow = true;
    trackGroup.add(arena);

    // 주로 — 붉은 흙 고리
    var lane = new T.Mesh(new T.ShapeGeometry(ellipseRingShape(TRACK_AX, TRACK_AZ, 1.95), 96),
      mat(0xd98f6a, { rough: 0.92 }));
    lane.rotation.x = -Math.PI / 2;
    lane.position.set(TRACK_CX, 0.03, TRACK_CZ);
    lane.receiveShadow = true;
    trackGroup.add(lane);

    // 결승선 근처에 살짝 밝은 띠(주로의 결)
    var sheen = new T.Mesh(new T.ShapeGeometry(ellipseRingShape(TRACK_AX - 0.5, TRACK_AZ - 0.5, 0.5), 96),
      mat(0xe6a37c, { rough: 0.9 }));
    sheen.rotation.x = -Math.PI / 2;
    sheen.position.set(TRACK_CX, 0.031, TRACK_CZ);
    trackGroup.add(sheen);

    // 안쪽 잔디
    var infield = new T.Mesh(new T.CircleGeometry(1, 64), mat(0x8cc96e, { rough: 0.95 }));
    infield.scale.set(TRACK_AX - 1.75, TRACK_AZ - 1.75, 1);
    infield.rotation.x = -Math.PI / 2;
    infield.position.set(TRACK_CX, 0.036, TRACK_CZ);
    trackGroup.add(infield);
    var infieldRim = new T.Mesh(new T.ShapeGeometry(ellipseRingShape(TRACK_AX - 1.72, TRACK_AZ - 1.72, 0.06), 96),
      mat(0x6fae57, { rough: 0.95 }));
    infieldRim.rotation.x = -Math.PI / 2;
    infieldRim.position.set(TRACK_CX, 0.037, TRACK_CZ);
    trackGroup.add(infieldRim);

    // 차선 2줄 — 두 주자가 달리는 선
    [1, -1].forEach(function (side) {
      var ax = LANE_X + LANE_OFFSET * side;
      var az = LANE_Z + LANE_OFFSET * side;
      var line = new T.Mesh(new T.ShapeGeometry(ellipseRingShape(ax, az, 0.05), 96),
        new T.MeshBasicMaterial({ color: 0xfff6e2 }));
      line.rotation.x = -Math.PI / 2;
      line.position.set(TRACK_CX, 0.039, TRACK_CZ);
      trackGroup.add(line);
    });

    // 결승선 — 체크무늬 띠
    var checker = (function () {
      var c = document.createElement('canvas');
      c.width = 64;
      c.height = 16;
      var g2 = c.getContext('2d');
      for (var y = 0; y < 2; y++) {
        for (var x = 0; x < 8; x++) {
          g2.fillStyle = ((x + y) % 2) ? '#2e2634' : '#fff8ec';
          g2.fillRect(x * 8, y * 8, 8, 8);
        }
      }
      return new T.CanvasTexture(c);
    })();
    var finish = new T.Mesh(new T.PlaneGeometry(1.95, 0.5), new T.MeshBasicMaterial({ map: checker }));
    finish.rotation.x = -Math.PI / 2;
    finish.position.set(TRACK_CX + LANE_X + 0.2, 0.041, TRACK_CZ);
    trackGroup.add(finish);

    // 결승 아치 — 기둥 두 개 + "결승" 판
    [1, -1].forEach(function (sz) {
      cyl(trackGroup, 0.05, 0.06, 2.0, 0xfff8ec, TRACK_CX + LANE_X + 0.2, 1.0, TRACK_CZ + sz * 1.35, { seg: 10 });
    });
    var banner = new T.Mesh(new T.PlaneGeometry(2.7, 0.42),
      new T.MeshBasicMaterial({ map: textTexture('결승', { w: 512, h: 96, size: 62, color: '#5a2a2a' }) }));
    banner.position.set(TRACK_CX + LANE_X + 0.2, 2.05, TRACK_CZ);
    banner.rotation.y = Math.PI / 2;
    trackGroup.add(banner);

    // 심판대 — 결승선 옆 둥근 단상 + 깃발
    var post = { x: TRACK_CX + 5.9, z: 1.5 };
    cyl(trackGroup, 0.62, 0.7, 0.12, 0xf2e8d5, post.x, 0.06, post.z, { seg: 24 });
    cyl(trackGroup, 0.05, 0.06, 1.7, 0x6b5a49, post.x + 0.42, 0.85, post.z + 0.2, { seg: 8 });
    var flagTex = (function () {
      var c = document.createElement('canvas');
      c.width = 64;
      c.height = 40;
      var g2 = c.getContext('2d');
      for (var y = 0; y < 5; y++) {
        for (var x = 0; x < 8; x++) {
          g2.fillStyle = ((x + y) % 2) ? '#2e2634' : '#fff8ec';
          g2.fillRect(x * 8, y * 8, 8, 8);
        }
      }
      return new T.CanvasTexture(c);
    })();
    var flag = new T.Mesh(new T.PlaneGeometry(0.46, 0.3), new T.MeshBasicMaterial({ map: flagTex, side: T.DoubleSide }));
    flag.position.set(post.x + 0.62, 1.66, post.z + 0.2);
    trackGroup.add(flag);

    // 트랙 둘레 나무 — 마당 가장자리(타원 안쪽에만)
    [[0.55, 0.98], [2.35, 0.96], [3.75, 0.9], [4.9, 0.86], [1.45, 1.0]].forEach(function (p) {
      var ang = p[0];
      var k = p[1];
      makeTree(TRACK_CX + Math.cos(ang) * (TRACK_AX + 0.5) * k,
        TRACK_CZ + Math.sin(ang) * (TRACK_AZ + 0.5) * k, 0.66 + Math.random() * 0.12);
    });
    [[2.8, 0.98], [5.05, 0.92]].forEach(function (p) {
      makeLamp(TRACK_CX + Math.cos(p[0]) * (TRACK_AX + 0.4) * p[1],
        TRACK_CZ + Math.sin(p[0]) * (TRACK_AZ + 0.4) * p[1], 2.2);
    });

    // 트랙 표지판 — "🏁 트랙"
    var sign = new T.Mesh(new T.PlaneGeometry(1.7, 0.44),
      new T.MeshBasicMaterial({
        map: textTexture('🏁 트랙', { w: 512, h: 128, size: 64, bg: 'rgba(255,248,236,0.92)', color: '#7a3b3b' }),
        transparent: true
      }));
    sign.position.set(TRACK_CX, 1.05, TRACK_CZ + TRACK_AZ + 1.5);
    sign.rotation.y = Math.PI;
    trackGroup.add(sign);
    cyl(trackGroup, 0.04, 0.05, 1.0, 0x9a7b58, TRACK_CX, 0.5, TRACK_CZ + TRACK_AZ + 1.5, { seg: 8 });
  })();

  // ---------------------------------------------------------------- 오른쪽 상점 (상인 · 장비/집)
  var shopGroup = new T.Group();
  scene.add(shopGroup);

  (function buildShop() {
    // 상점 마당 — 마을과 이어지는 둥근 사각형 흙바닥
    var plaza = new T.Mesh(
      groundUv(new T.ShapeGeometry(roundRectShape(5.7, 4.0, 1.6), 64), 0.28),
      new T.MeshStandardMaterial({ color: 0xe9cfa2, map: groundTex, roughness: 0.97, metalness: 0.02 })
    );
    plaza.rotation.x = -Math.PI / 2;
    plaza.position.set(SHOP_CX + 0.6, 0.018, SHOP_CZ);
    plaza.receiveShadow = true;
    shopGroup.add(plaza);

    // 가게 앞 다진 마당 + 손님 줄 서는 자리 표시
    var fore = new T.Mesh(groundUv(new T.PlaneGeometry(4.4, 5.6), 0.28), new T.MeshStandardMaterial({
      color: 0xe4c795, map: groundTex, roughness: 0.96, metalness: 0.02
    }));
    fore.rotation.x = -Math.PI / 2;
    fore.position.set(SHOP_CX - 2.2, 0.022, SHOP_CZ);
    fore.receiveShadow = true;
    shopGroup.add(fore);

    var g = new T.Group();
    g.position.set(SHOP_CX + 0.9, 0, SHOP_CZ);
    g.rotation.y = -Math.PI / 2; // 정면(로컬 +z)이 마을 쪽(서쪽)을 본다
    shopGroup.add(g);

    var wall = 0xf7e7c6;
    var wood = 0xb98a5a;
    var accent = 0xd9776a;

    // 기단 · 벽 · 기둥
    rbox(g, 4.4, 0.16, 3.3, 0.05, 0xe9d8b8, 0, 0.08, 0, { rough: 0.9 });
    rbox(g, 4.1, 2.1, 3.1, 0.08, null, 0, 1.21, 0, { material: mat(wall, { rough: 0.9 }) });
    [[-2.0, 1.5], [2.0, 1.5], [-2.0, -1.5], [2.0, -1.5]].forEach(function (c) {
      box(g, 0.14, 2.1, 0.14, null, c[0], 1.21, c[1], { material: mat(wood, { rough: 0.75 }) });
    });

    // 지붕 — 넓게 내민 판 + 처마
    box(g, 4.7, 0.16, 3.7, null, 0, 2.34, 0, { material: mat(accent, { rough: 0.7 }) });
    box(g, 4.9, 0.1, 3.9, null, 0, 2.44, 0, { material: mat(0xb85f55, { rough: 0.7 }) });
    box(g, 2.0, 0.42, 2.0, null, 0, 2.66, 0, { material: mat(wall, { rough: 0.85 }) });

    // 차양 — 줄무늬 천
    var awningTex = (function () {
      var c = document.createElement('canvas');
      c.width = 128;
      c.height = 32;
      var g2 = c.getContext('2d');
      for (var i = 0; i < 8; i++) {
        g2.fillStyle = i % 2 ? '#fff6e4' : '#e08a72';
        g2.fillRect(i * 16, 0, 16, 32);
      }
      return new T.CanvasTexture(c);
    })();
    var awning = new T.Mesh(new T.PlaneGeometry(3.9, 1.0),
      new T.MeshStandardMaterial({ map: awningTex, side: T.DoubleSide, roughness: 0.85 }));
    awning.rotation.x = -0.62;
    awning.position.set(0, 2.02, 1.95);
    g.add(awning);

    // 간판 — "상점"
    var board = new T.Mesh(new T.PlaneGeometry(1.9, 0.52),
      new T.MeshBasicMaterial({
        map: textTexture('상점', { w: 512, h: 140, size: 82, bg: 'rgba(255,248,236,0.96)', color: '#8a3f34' }),
        transparent: true
      }));
    board.position.set(0, 2.72, 1.6);
    g.add(board);

    // 진열창 + 상품(운동화·칩·집 모형)
    [-1.15, 1.15].forEach(function (sx) {
      rbox(g, 1.15, 0.95, 0.08, 0.03, null, sx, 1.45, 1.56,
        { material: mat(0x2a2732, { rough: 0.3, metal: 0.4 }) });
      var glow = new T.Mesh(new T.PlaneGeometry(1.02, 0.82), new T.MeshBasicMaterial({ color: 0xffe3ab }));
      glow.position.set(sx, 1.45, 1.61);
      g.add(glow);
      // 상품 실루엣
      box(g, 0.26, 0.12, 0.14, null, sx - 0.26, 1.24, 1.62, { material: mat(0xff8f6a, { rough: 0.6 }) });
      box(g, 0.22, 0.1, 0.1, null, sx + 0.02, 1.24, 1.62, { material: mat(0x8fd0ff, { rough: 0.5 }) });
      var miniHouse = new T.Mesh(new T.ConeGeometry(0.11, 0.14, 4), mat(0x9ad98a, { rough: 0.7 }));
      miniHouse.rotation.y = Math.PI / 4;
      miniHouse.position.set(sx + 0.28, 1.4, 1.62);
      g.add(miniHouse);
    });

    // 계산대 — 손님이 물건을 받는 자리
    rbox(g, 2.2, 0.72, 0.55, 0.04, null, -0.2, 0.5, 2.55, { material: mat(wood, { rough: 0.8 }) });
    box(g, 2.26, 0.06, 0.6, null, -0.2, 0.88, 2.55, { material: mat(0xfff3dc, { rough: 0.7 }) });
    box(g, 0.3, 0.18, 0.2, null, 0.62, 0.97, 2.55, { material: mat(0x5a5266, { rough: 0.5, metal: 0.3 }) });

    // 가격 팻말 — "운동화 · 칩 · 집"
    var price = new T.Mesh(new T.PlaneGeometry(1.5, 0.4),
      new T.MeshBasicMaterial({
        map: textTexture('운동화 · 터보칩 · 집', { w: 640, h: 160, size: 52, bg: 'rgba(255,248,236,0.92)', color: '#4a3a2a' }),
        transparent: true
      }));
    price.position.set(-1.55, 1.5, 2.2);
    price.rotation.y = 0.18;
    g.add(price);

    // 나무 상자 · 화분 · 깃발
    [[-2.4, 2.3], [-2.15, 2.6], [2.5, 2.25]].forEach(function (p) {
      box(g, 0.34, 0.3, 0.34, null, p[0], 0.16, p[1], { material: mat(0xc8a173, { rough: 0.85 }) });
    });
    var openFlag = new T.Mesh(new T.PlaneGeometry(0.5, 0.3),
      new T.MeshBasicMaterial({ map: textTexture('OPEN', { w: 256, h: 96, size: 44, bg: 'rgba(255,226,150,0.95)', color: '#7a4b00' }), transparent: true }));
    openFlag.position.set(2.35, 1.9, 1.75);
    g.add(openFlag);
    cyl(g, 0.03, 0.03, 1.2, 0x8a7358, 2.35, 1.2, 1.75, { seg: 8 });

    // 뾰족 지붕 위 깃발
    cyl(g, 0.02, 0.02, 0.5, 0x8a7358, 0, 3.1, 0, { seg: 6 });
    var topFlag = new T.Mesh(new T.PlaneGeometry(0.34, 0.22), new T.MeshBasicMaterial({ map: textTexture('상', { w: 96, h: 96, size: 64, bg: 'rgba(224,138,114,0.95)', color: '#fff8ec' }), transparent: true, side: T.DoubleSide }));
    topFlag.position.set(0.17, 3.2, 0);
    g.add(topFlag);

    dropShadow(g, 5.2, 0.028);

    // 상점 마당 둘레 나무·가로등
    [[-4.2, 3.1], [-1.2, 3.4], [3.9, 3.0], [4.9, -2.6], [1.6, -3.4]].forEach(function (p) {
      makeTree(SHOP_CX + 0.4 + p[0], SHOP_CZ + p[1], 0.68 + Math.random() * 0.14);
    });
    [[-4.6, -2.4], [4.2, 2.4]].forEach(function (p) {
      makeLamp(SHOP_CX + 0.4 + p[0], SHOP_CZ + p[1], 2.2);
    });
  })();

  function Robot(p) {
    this.id = p.id;
    this.group = new T.Group();
    this.body = new T.Group();
    this.head = new T.Group();
    this.arms = [];
    this.antennas = [];
    this.tips = [];
    this.wheels = [];
    this.cur = { x: p.x || 0, y: p.y || 0, z: p.z || 0 };
    this.target = { x: p.x || 0, y: p.y || 0, z: p.z || 0 };
    this.face = Math.PI / 2 - (p.face || 0);
    this.targetFace = this.face;
    this.stateId = -1;
    this.data = p;
    this.pulse = Math.random() * 6.28;
    this.lastX = this.cur.x;
    this.lastZ = this.cur.z;
    this.speed = 0;
    this.effects = [];
    this.nextEffect = 1 + Math.random() * 2;
    this.lens = [new LensCanvas(), new LensCanvas()];
    this.mouthCanvas = document.createElement('canvas');
    this.mouthCanvas.width = 192;
    this.mouthCanvas.height = 64;
    this.mouthCtx = this.mouthCanvas.getContext('2d');
    this.mouthTex = new T.CanvasTexture(this.mouthCanvas);
    this.build(p);
  }

  Robot.prototype.build = function (p) {
    var bodyColor = shade(p.color, 0.72);
    var accentColor = shade(p.accent, 0.88);
    this.bodyMat = new T.MeshStandardMaterial({
      color: bodyColor, metalness: 0.48, roughness: 0.48
    });
    this.darkMat = new T.MeshStandardMaterial({
      color: new T.Color(0x23232c), metalness: 0.72, roughness: 0.34
    });
    this.accentMat = new T.MeshStandardMaterial({
      color: accentColor, metalness: 0.3, roughness: 0.6
    });
    this.ledMat = new T.MeshBasicMaterial({ color: 0xffd27a });
    this.ledMat2 = new T.MeshBasicMaterial({ color: 0xfff0c0 });
    this.glassMat = new T.MeshStandardMaterial({
      color: new T.Color(0x0c0c12), metalness: 0.9, roughness: 0.12
    });

    // ---- 캐터필러 궤도 2개
    var self = this;
    [-1, 1].forEach(function (side) {
      var tread = new T.Mesh(boxGeo(0.22, 0.2, 0.52), self.darkMat);
      tread.position.set(side * 0.29, 0.12, 0);
      tread.castShadow = true;
      tread.receiveShadow = true;
      self.body.add(tread);
      // 무한궤도 이빨
      var beltMat = new T.MeshStandardMaterial({
        color: shade(p.accent, 0.55), metalness: 0.5, roughness: 0.6
      });
      var belt = new T.Mesh(boxGeo(0.235, 0.055, 0.46), beltMat);
      belt.position.set(side * 0.29, 0.185, 0);
      self.body.add(belt);
      for (var w = -1; w <= 1; w += 2) {
        var gear = new T.Mesh(cylGeo(0.075, 0.075, 0.06, 14), self.darkMat);
        gear.rotation.z = Math.PI / 2;
        gear.position.set(side * 0.4, 0.11, w * 0.16);
        self.body.add(gear);
        var hub = new T.Mesh(cylGeo(0.026, 0.026, 0.07, 10), self.ledMat);
        hub.rotation.z = Math.PI / 2;
        hub.position.set(side * 0.43, 0.11, w * 0.16);
        self.body.add(hub);
        self.wheels.push(gear);
      }
    });

    // ---- 섀시
    var chassis = new T.Mesh(roundedBoxGeo(0.64, 0.38, 0.42, 0.08), this.bodyMat);
    chassis.position.set(0, 0.46, 0);
    chassis.castShadow = true;
    chassis.receiveShadow = true;
    this.body.add(chassis);

    var bumper = new T.Mesh(roundedBoxGeo(0.62, 0.075, 0.4, 0.03), this.accentMat);
    bumper.position.set(0, 0.255, 0);
    this.body.add(bumper);

    var collar = new T.Mesh(roundedBoxGeo(0.5, 0.1, 0.34, 0.04), this.darkMat);
    collar.position.set(0, 0.71, 0);
    this.body.add(collar);

    var topPlate = new T.Mesh(roundedBoxGeo(0.5, 0.035, 0.32, 0.02), this.accentMat);
    topPlate.position.set(0, 0.665, 0);
    this.body.add(topPlate);

    var rivetMat = new T.MeshStandardMaterial({ color: new T.Color(0x6a5a52), metalness: 0.8, roughness: 0.35 });
    [[-0.27, 0.33], [0.27, 0.33], [-0.27, 0.61], [0.27, 0.61]].forEach(function (rv) {
      var r = new T.Mesh(sphereGeo(0.016), rivetMat);
      r.position.set(rv[0], rv[1], 0.212);
      self.body.add(r);
    });

    // ---- 가슴 LED 패널
    var panel = new T.Mesh(roundedBoxGeo(0.36, 0.32, 0.05, 0.03), this.glassMat);
    panel.position.set(0, 0.5, 0.21);
    this.body.add(panel);

    this.gauges = [];
    var gaugeColors = [0x79e0a4, 0x80b8ff, 0xffd27a];
    for (var gi = 0; gi < 3; gi++) {
      var bar = new T.Mesh(boxGeo(0.07, 0.1, 0.012), new T.MeshBasicMaterial({ color: gaugeColors[gi] }));
      bar.position.set(-0.09 + gi * 0.09, 0.575, 0.242);
      this.body.add(bar);
      this.gauges.push(bar);
    }
    this.heartLed = new T.Mesh(sphereGeo(0.024), new T.MeshBasicMaterial({ color: 0xff8a9e }));
    this.heartLed.position.set(0.12, 0.575, 0.242);
    this.body.add(this.heartLed);

    // ---- 갑판 표시창(입) — 로봇은 말하지 않고 LED 로만 표정을 낸다
    var mouth = new T.Mesh(
      new T.PlaneGeometry(0.32, 0.11),
      new T.MeshBasicMaterial({ map: this.mouthTex, transparent: true, depthWrite: false })
    );
    mouth.position.set(0, 0.41, 0.243);
    this.body.add(mouth);

    // ---- 집게 팔 2개
    [-1, 1].forEach(function (side) {
      var shoulder = new T.Group();
      shoulder.position.set(side * 0.34, 0.6, 0);
      var joint = new T.Mesh(cylGeo(0.05, 0.05, 0.07, 12), self.darkMat);
      joint.rotation.z = Math.PI / 2;
      shoulder.add(joint);
      var upper = new T.Mesh(roundedBoxGeo(0.08, 0.2, 0.1, 0.03), self.bodyMat);
      upper.position.set(0, -0.11, 0);
      upper.castShadow = true;
      shoulder.add(upper);
      var elbow = new T.Mesh(sphereGeo(0.045), self.darkMat);
      elbow.position.set(0, -0.23, 0);
      shoulder.add(elbow);
      var fore = new T.Mesh(roundedBoxGeo(0.07, 0.18, 0.08, 0.025), self.bodyMat);
      fore.position.set(0, -0.33, 0);
      shoulder.add(fore);
      var claw = new T.Group();
      claw.position.set(0, -0.44, 0);
      [-1, 1].forEach(function (s2) {
        var finger = new T.Mesh(boxGeo(0.028, 0.09, 0.03), self.darkMat);
        finger.position.set(s2 * 0.035, -0.025, 0);
        finger.rotation.z = s2 * 0.35;
        claw.add(finger);
      });
      var wrist = new T.Mesh(sphereGeo(0.02), self.ledMat);
      claw.add(wrist);
      shoulder.add(claw);
      shoulder.userData.side = side;
      self.body.add(shoulder);
      self.arms.push(shoulder);
    });

    // ---- 목 + 쌍안경 카메라 헤드
    var neck = new T.Mesh(cylGeo(0.055, 0.065, 0.13, 12), this.darkMat);
    neck.position.set(0, 0.81, 0);
    this.body.add(neck);

    this.head.position.set(0, 0.93, 0);
    this.body.add(this.head);
    var housing = new T.Mesh(roundedBoxGeo(0.56, 0.28, 0.28, 0.06), this.bodyMat);
    housing.castShadow = true;
    this.head.add(housing);
    var brow = new T.Mesh(roundedBoxGeo(0.5, 0.05, 0.05, 0.02), this.accentMat);
    brow.position.set(0, 0.15, 0.1);
    this.head.add(brow);

    this.pupils = [];
    var selfHead = this;
    [-1, 1].forEach(function (side, idx) {
      var barrel = new T.Mesh(cylGeo(0.078, 0.088, 0.1, 16), selfHead.darkMat);
      barrel.rotation.x = Math.PI / 2;
      barrel.position.set(side * 0.115, 0.0, 0.14);
      selfHead.head.add(barrel);
      var bezel = new T.Mesh(new T.TorusGeometry(0.08, 0.013, 8, 20), selfHead.accentMat);
      bezel.position.set(side * 0.115, 0, 0.192);
      selfHead.head.add(bezel);
      var glass = new T.Mesh(new T.CircleGeometry(0.074, 20), selfHead.glassMat);
      glass.position.set(side * 0.115, 0, 0.188);
      selfHead.head.add(glass);
      var pupil = new T.Mesh(
        new T.PlaneGeometry(0.12, 0.12),
        new T.MeshBasicMaterial({
          map: selfHead.lens[idx].tex, transparent: true, depthWrite: false
        })
      );
      pupil.position.set(side * 0.115, 0, 0.195);
      selfHead.head.add(pupil);
      selfHead.pupils.push(pupil);
    });

    // ---- 개성 안테나 4종 (끝에 신호 램프)
    var style = p.id % 4;
    var tipMat = new T.MeshBasicMaterial({ color: 0xffd27a });
    if (style === 0) {
      var stalk = new T.Mesh(cylGeo(0.01, 0.012, 0.26, 8), this.darkMat);
      stalk.position.set(0, 0.26, -0.02);
      this.head.add(stalk);
      var tip = new T.Mesh(sphereGeo(0.026), tipMat);
      tip.position.set(0, 0.39, -0.02);
      this.head.add(tip);
      this.tips.push(tip);
    } else if (style === 1) {
      [-0.09, 0.09].forEach(function (sx) {
        var st = new T.Mesh(cylGeo(0.008, 0.01, 0.18, 6), self.darkMat);
        st.position.set(sx, 0.22, castZ(sx));
        self.head.add(st);
        var tp = new T.Mesh(sphereGeo(0.022), tipMat);
        tp.position.set(sx, 0.32, castZ(sx));
        self.head.add(tp);
        self.tips.push(tp);
      });
    } else if (style === 2) {
      var mast = new T.Mesh(cylGeo(0.01, 0.012, 0.16, 8), this.darkMat);
      mast.position.set(0, 0.21, -0.03);
      this.head.add(mast);
      var dish = new T.Mesh(cylGeo(0.09, 0.09, 0.012, 16), this.accentMat);
      dish.position.set(0, 0.3, -0.03);
      dish.rotation.x = -0.5;
      this.head.add(dish);
      var dtip = new T.Mesh(sphereGeo(0.025), tipMat);
      dtip.position.set(0, 0.33, 0.05);
      this.head.add(dtip);
      this.tips.push(dtip);
    } else {
      var stalk2 = new T.Mesh(cylGeo(0.012, 0.012, 0.13, 8), this.darkMat);
      stalk2.position.set(0, 0.19, -0.02);
      this.head.add(stalk2);
      var ball = new T.Mesh(sphereGeo(0.045), tipMat);
      ball.position.set(0, 0.28, -0.02);
      this.head.add(ball);
      this.tips.push(ball);
    }

    // ---- 바닥 그림자 + 선택 링
    this.shadow = new T.Mesh(
      new T.PlaneGeometry(1.0, 1.0),
      new T.MeshBasicMaterial({ color: 0x4a3428, map: shadowTex, transparent: true, depthWrite: false, opacity: 0.85 })
    );
    this.shadow.rotation.x = -Math.PI / 2;
    this.shadow.position.y = 0.012;
    this.group.add(this.shadow);

    this.ring = new T.Mesh(
      new T.TorusGeometry(0.44, 0.014, 8, 40),
      new T.MeshBasicMaterial({ color: 0xffc440, transparent: true, opacity: 0.9 })
    );
    this.ring.rotation.x = -Math.PI / 2;
    this.ring.position.y = 0.02;
    this.ring.visible = false;
    this.group.add(this.ring);

    this.group.add(this.body);
    this.pickables = [chassis, housing];
    for (var pi = 0; pi < this.pickables.length; pi++) {
      this.pickables[pi].userData.petId = this.id;
    }

    // ---- 머리 위 이름·보유 금액 표 (v1.3.0 경제 HUD)
    this.labelCanvas = document.createElement('canvas');
    this.labelCanvas.width = 384;
    this.labelCanvas.height = 96;
    this.labelCtx = this.labelCanvas.getContext('2d');
    this.labelTex = new T.CanvasTexture(this.labelCanvas);
    this.labelTex.minFilter = T.LinearFilter;
    this.label = new T.Sprite(new T.SpriteMaterial({
      map: this.labelTex, transparent: true, depthWrite: false
    }));
    this.label.scale.set(1.42, 0.355, 1);
    this.label.position.set(0, 1.62, 0);
    this.group.add(this.label);

    // ---- 말풍선(내기 제안·판정) — 필요할 때만 보인다
    this.bubbleCanvas = document.createElement('canvas');
    this.bubbleCanvas.width = 512;
    this.bubbleCanvas.height = 160;
    this.bubbleCtx = this.bubbleCanvas.getContext('2d');
    this.bubbleTex = new T.CanvasTexture(this.bubbleCanvas);
    this.bubble = new T.Sprite(new T.SpriteMaterial({
      map: this.bubbleTex, transparent: true, depthWrite: false
    }));
    this.bubble.scale.set(1.9, 0.59, 1);
    this.bubble.position.set(0, 2.28, 0);
    this.bubble.visible = false;
    this.group.add(this.bubble);

    scene.add(this.group);
  };

  /** 참: 만 원 단위 금액 표기 — 1,024만 / 9,800원 */
  function moneyText(n) {
    n = Math.max(0, Math.round(n || 0));
    var s = String(n).replace(/\B(?=(\d{3})+(?!\d))/g, ',');
    if (n >= 10000) {
      var man = Math.round(n / 10000);
      return String(man).replace(/\B(?=(\d{3})+(?!\d))/g, ',') + '만';
    }
    return s + '원';
  }

  /** 머리 위 이름·금액을 다시 그린다(금액이 바뀔 때만). */
  Robot.prototype.drawLabel = function (p) {
    var text = (p.role === 'referee' ? '심판 ' : (p.role === 'merchant' ? '상인 ' : '')) + p.name;
    var key = text + '|' + p.money;
    if (this.labelKey === key) return;
    this.labelKey = key;
    var g = this.labelCtx;
    var w = this.labelCanvas.width;
    var h = this.labelCanvas.height;
    g.clearRect(0, 0, w, h);
    var pad = 10;
    g.fillStyle = p.role === 'villager' || !p.role ? 'rgba(255,252,244,0.88)' : 'rgba(255,240,214,0.92)';
    var r = 22;
    g.beginPath();
    g.moveTo(pad + r, pad);
    g.lineTo(w - pad - r, pad);
    g.quadraticCurveTo(w - pad, pad, w - pad, pad + r);
    g.lineTo(w - pad, h - pad - r);
    g.quadraticCurveTo(w - pad, h - pad, w - pad - r, h - pad);
    g.lineTo(pad + r, h - pad);
    g.quadraticCurveTo(pad, h - pad, pad, h - pad - r);
    g.lineTo(pad, pad + r);
    g.quadraticCurveTo(pad, pad, pad + r, pad);
    g.fill();
    g.textBaseline = 'middle';
    g.textAlign = 'left';
    g.font = 'bold 36px "Noto Sans KR", Roboto, sans-serif';
    g.fillStyle = '#3a2e3c';
    g.fillText(text, pad + 18, h / 2);
    g.textAlign = 'right';
    g.fillStyle = p.money < 500000 ? '#b0402e' : '#1d5c3a';
    g.fillText(moneyText(p.money), w - pad - 18, h / 2);
    this.labelTex.needsUpdate = true;
  };

  /** 말풍선 한 줄 — 내기 제안·판정을 머리 위에 띄운다. */
  Robot.prototype.say = function (text, ms) {
    var g = this.bubbleCtx;
    var w = this.bubbleCanvas.width;
    var h = this.bubbleCanvas.height;
    g.clearRect(0, 0, w, h);
    g.fillStyle = 'rgba(255,252,244,0.95)';
    g.strokeStyle = 'rgba(150,120,90,0.35)';
    g.lineWidth = 4;
    var r = 28;
    g.beginPath();
    g.moveTo(6 + r, 6);
    g.lineTo(w - 6 - r, 6);
    g.quadraticCurveTo(w - 6, 6, w - 6, 6 + r);
    g.lineTo(w - 6, h - 6 - r);
    g.quadraticCurveTo(w - 6, h - 6, w - 6 - r, h - 6);
    g.lineTo(6 + r, h - 6);
    g.quadraticCurveTo(6, h - 6, 6, h - 6 - r);
    g.lineTo(6, 6 + r);
    g.quadraticCurveTo(6, 6, 6 + r, 6);
    g.closePath();
    g.fill();
    g.stroke();
    g.fillStyle = '#3a2e3c';
    g.font = 'bold 40px "Noto Sans KR", Roboto, sans-serif';
    g.textAlign = 'center';
    g.textBaseline = 'middle';
    var msg = String(text || '');
    // 너무 길면 두 줄로 나눈다
    if (msg.length > 16) {
      var cut = msg.length >> 1;
      g.font = 'bold 34px "Noto Sans KR", Roboto, sans-serif';
      g.fillText(msg.slice(0, cut), w / 2, h / 2 - 26);
      g.fillText(msg.slice(cut), w / 2, h / 2 + 26);
    } else {
      g.fillText(msg, w / 2, h / 2);
    }
    this.bubbleTex.needsUpdate = true;
    this.bubble.visible = true;
    this.bubbleUntil = performance.now() + (ms || 2400);
  };

  function castZ(sx) { return sx > 0 ? 0.02 : -0.02; }

  Robot.prototype.apply = function (p, animate) {
    this.data = p;
    this.drawLabel(p);
    this.label.visible = labelsOn;
    this.target.x = p.x;
    this.target.y = p.y;
    this.target.z = p.z;
    this.targetFace = Math.PI / 2 - (p.face !== undefined ? p.face : 0);
    if (!animate) {
      this.cur.x = p.x;
      this.cur.y = p.y;
      this.cur.z = p.z;
      this.face = this.targetFace;
    }
    if (p.state.id !== this.stateId) {
      this.stateId = p.state.id;
      this.paint(p);
    }
    this.tint(p);
  };

  Robot.prototype.tint = function (p) {
    var c = p.state.color || [255, 200, 120];
    var a = p.state.accent || [255, 236, 180];
    if (this.stateColor !== c.join(',')) {
      this.stateColor = c.join(',');
      this.ledMat.color.setRGB(c[0] / 255, c[1] / 255, c[2] / 255);
      this.ledMat2.color.setRGB(
        Math.min(1, (c[0] + 60) / 255),
        Math.min(1, (c[1] + 60) / 255),
        Math.min(1, (c[2] + 60) / 255)
      );
      this.ring.material.color.setRGB(a[0] / 255, a[1] / 255, a[2] / 255);
      for (var i = 0; i < this.tips.length; i++) this.tips[i].material = this.ledMat;
      this.lensDirty = true;
    }
    this.gaugeVals = [
      clamp(p.energy || 0, 0, 1),
      clamp(p.confidence || 0, 0, 1),
      clamp((p.state.id % 4) / 3, 0.08, 1)
    ];
  };

  Robot.prototype.paint = function (p) {
    var face = p.state.face || {};
    var c = p.state.color || [255, 200, 120];
    var hex = css(c);
    for (var i = 0; i < this.lens.length; i++) {
      this.lens[i].draw(face.eye || 'round', hex);
    }
    this.drawMouth(face.mouth || 'smile', face.mouthOpen || 0.2, face.mouthWidth || 1, hex);
  };

  Robot.prototype.drawMouth = function (mouth, open, width, hex) {
    var g = this.mouthCtx;
    var w = this.mouthCanvas.width;
    var h = this.mouthCanvas.height;
    g.clearRect(0, 0, w, h);
    g.strokeStyle = hex;
    g.fillStyle = hex;
    g.shadowColor = hex;
    g.shadowBlur = 10;
    g.lineWidth = 7;
    g.lineCap = 'round';
    var cx = w / 2;
    var cy = h / 2;
    var halfW = 40 * width;
    var o = open * 34;
    g.lineWidth = 11;
    g.shadowBlur = 16;
    switch (mouth) {
      case 'open_smile':
      case 'grin':
        g.beginPath();
        g.moveTo(cx - halfW, cy - 4);
        g.quadraticCurveTo(cx, cy + 8 + o * 1.4, cx + halfW, cy - 4);
        g.closePath();
        g.fill();
        break;
      case 'small_o':
        g.beginPath();
        g.arc(cx, cy, 8 + o * 0.6, 0, Math.PI * 2);
        g.fill();
        break;
      case 'gasp':
        g.beginPath();
        g.ellipse(cx, cy, 14, 18, 0, 0, Math.PI * 2);
        g.fill();
        break;
      case 'wavy':
        g.beginPath();
        g.moveTo(cx - halfW, cy);
        g.bezierCurveTo(cx - halfW / 2, cy - 12, cx - 10, cy + 12, cx, cy);
        g.bezierCurveTo(cx + 10, cy - 12, cx + halfW / 2, cy + 12, cx + halfW, cy);
        g.stroke();
        break;
      case 'flat':
        g.beginPath();
        g.moveTo(cx - halfW * 0.7, cy);
        g.lineTo(cx + halfW * 0.7, cy);
        g.stroke();
        break;
      case 'pout':
        g.beginPath();
        g.arc(cx, cy + 8, 14, Math.PI * 1.15, Math.PI * 1.85);
        g.stroke();
        break;
      case 'frown':
        g.beginPath();
        g.arc(cx, cy + 16, 22, Math.PI * 1.2, Math.PI * 1.8);
        g.stroke();
        break;
      case 'cat':
        g.beginPath();
        g.arc(cx - 14, cy, 13, 0, Math.PI);
        g.arc(cx + 14, cy, 13, 0, Math.PI);
        g.stroke();
        break;
      case 'tongue':
        g.beginPath();
        g.arc(cx, cy - 2, 22, 0, Math.PI);
        g.stroke();
        g.beginPath();
        g.ellipse(cx + 8, cy + 12, 9, 12, 0, 0, Math.PI * 2);
        g.fill();
        break;
      case 'munch':
        g.beginPath();
        g.arc(cx, cy, 12, 0, Math.PI * 2);
        g.stroke();
        g.beginPath();
        g.arc(cx, cy, 5, 0, Math.PI * 2);
        g.fill();
        break;
      case 'yawn':
        g.beginPath();
        g.ellipse(cx, cy, 16, 8 + o * 0.7, 0, 0, Math.PI * 2);
        g.fill();
        break;
      case 'smirk':
        g.beginPath();
        g.moveTo(cx - halfW * 0.7, cy + 2);
        g.quadraticCurveTo(cx, cy + 4 + o, cx + halfW, cy - 8);
        g.stroke();
        break;
      case 'smile':
      default:
        g.beginPath();
        g.arc(cx, cy - 6, halfW * 0.7, Math.PI * 0.18, Math.PI * 0.82);
        g.stroke();
        break;
    }
    this.mouthTex.needsUpdate = true;
  };

  Robot.prototype.headWorld = function (target) {
    return this.head.getWorldPosition(target);
  };
  Robot.prototype.tipWorld = function (target) {
    if (this.tips.length === 0) return this.headWorld(target);
    return this.tips[0].getWorldPosition(target);
  };

  Robot.prototype.update = function (dt, now, isSelected, talk, otherPos, lookAtCamera) {
    var p = this.data;
    if (!p) return;
    var st = p.state;
    var moving = Math.abs(this.target.x - this.cur.x) + Math.abs(this.target.z - this.cur.z);
    this.cur.x = approach(this.cur.x, this.target.x, 3.4, dt);
    this.cur.y = approach(this.cur.y, this.target.y, 8, dt);
    this.cur.z = approach(this.cur.z, this.target.z, 3.4, dt);
    var dx = this.cur.x - this.lastX;
    var dz = this.cur.z - this.lastZ;
    var step = Math.sqrt(dx * dx + dz * dz);
    this.speed = approach(this.speed, step / Math.max(dt, 0.001), 6, dt);
    this.lastX = this.cur.x;
    this.lastZ = this.cur.z;

    var face = this.targetFace;
    if (talk && otherPos) {
      face = Math.atan2(otherPos.x - this.cur.x, otherPos.z - this.cur.z);
    } else if (this.speed > 0.02 && step > 0.0002) {
      face = Math.atan2(dx, dz);
    }
    this.face = this.face + wrapAngle(face - this.face) * clamp(1 - Math.exp(-7 * dt), 0, 1);

    var bob = Math.abs(Math.sin((now * 0.001) * (1.4 + (st.motion.bounce || 0) * 2.2) + this.pulse)) *
      (0.008 + 0.035 * (st.motion.bounce || 0));
    var tremor = st.motion.tremor ? (Math.random() - 0.5) * st.motion.tremor * 0.02 : 0;
    this.group.position.set(this.cur.x + tremor, this.cur.y + bob, this.cur.z);
    this.group.rotation.y = this.face;

    // 통통 튀는 몸
    this.body.position.y = Math.abs(Math.sin(now * 0.001 * (1.1 + (st.motion.breathHz || 1) * 0.5))) * 0.012;
    this.body.rotation.z = Math.sin(now * 0.0009 + this.pulse) * 0.012;

    // 고개: 상대 로봇 또는 카메라를 본다
    var headYaw = 0;
    var headPitch = 0;
    if (talk && otherPos) {
      var toPartner = wrapAngle(Math.atan2(otherPos.x - this.cur.x, otherPos.z - this.cur.z) - this.face);
      headYaw = clamp(toPartner, -0.9, 0.9) * 0.55;
      headPitch = 0.12;
    } else if (lookAtCamera) {
      headYaw = clamp(wrapAngle(Math.atan2(camera.position.x - this.cur.x, camera.position.z - this.cur.z) - this.face), -0.8, 0.8);
      headPitch = 0.08;
    }
    this.head.rotation.y = approach(this.head.rotation.y, headYaw, 5, dt);
    this.head.rotation.x = approach(this.head.rotation.x, headPitch, 5, dt);
    this.head.rotation.z = -((st.motion.tilt || 0) * Math.PI / 180) * 0.6 +
      Math.sin(now * 0.001 * 1.6 + this.pulse) * 0.02;

    // 눈 깜빡임 — 렌즈 안 LED 가 셔터처럼 닫힌다.
    var rate = st.motion.blinkRate || 1;
    var period = 3.6 / Math.max(0.05, rate);
    var phase = ((now * 0.001 + this.pulse) % period) / period;
    var open = 1;
    if (phase > 0.93) open = Math.abs(Math.cos(((phase - 0.93) / 0.07) * Math.PI));
    for (var i = 0; i < this.pupils.length; i++) {
      this.pupils[i].scale.y = Math.max(0.08, open);
      this.pupils[i].position.y = talk ? Math.sin(now * 0.004 + i) * 0.008 : 0;
    }

    // 팔 자세 — 감정의 tail/paw 를 집게 팔로 옮긴다.
    var pose = this.armPose(st.tail || 'wag', st.tailWag || 0.5, st.paw || 0.2, now);
    for (var a = 0; a < this.arms.length; a++) {
      var arm = this.arms[a];
      var side = arm.userData.side;
      arm.rotation.x = approach(arm.rotation.x, pose.x, 6, dt);
      arm.rotation.z = approach(arm.rotation.z, pose.z * side + pose.sway * Math.sin(now * 0.001 * 6 + a), 6, dt);
    }

    // 궤도 바퀴 회전
    var roll = this.speed * dt * 3.2;
    for (var w = 0; w < this.wheels.length; w++) {
      this.wheels[w].rotation.x += roll;
    }

    // 안테나 램프 — 신호를 보낼 때 깜빡인다.
    var blink = 0.55 + 0.45 * Math.abs(Math.sin(now * 0.001 * 4 + this.pulse));
    this.pulseLevel = blink;
    this.signalGlow = this.signalGlow === undefined ? 0 : this.signalGlow;
    var tipScale = 1 + this.signalGlow * 0.9;
    for (var t2 = 0; t2 < this.tips.length; t2++) {
      var tip = this.tips[t2];
      tip.scale.setScalar(tipScale * (this.tips.length > 1 ? 0.8 + blink * 0.2 : 1));
    }

    // 가슴 게이지 — 에너지·확신·감정 강도
    if (this.gauges && this.gaugeVals) {
      for (var g2 = 0; g2 < this.gauges.length; g2++) {
        var v = clamp(this.gaugeVals[g2], 0.06, 1);
        this.gauges[g2].scale.y = 0.2 + v * 0.8;
        this.gauges[g2].position.y = 0.49 + v * 0.04;
      }
    }
    if (this.heartLed) {
      var beat = 0.6 + 0.4 * Math.sin(now * 0.004 + this.pulse * 2);
      this.heartLed.scale.setScalar(0.8 + beat * 0.5 * (0.4 + (st.motion.bounce || 0)));
    }

    // 선택 링
    this.ring.visible = isSelected;
    if (isSelected) {
      var rs = 1 + Math.sin(now * 0.004) * 0.06;
      this.ring.scale.setScalar(rs);
      this.ring.material.opacity = 0.55 + 0.35 * Math.abs(Math.sin(now * 0.002));
    }

    this.shadow.material.opacity = 0.85 - clamp(this.cur.y * 3, 0, 0.4);
    this.shadow.position.y = 0.012 - this.cur.y;

    // 말풍선은 시간이 지나면 사라진다.
    if (this.bubble && this.bubble.visible && this.bubbleUntil && now > this.bubbleUntil) {
      this.bubble.visible = false;
    }
  };

  Robot.prototype.armPose = function (tail, wag, paw, now) {
    var x = 0.12;
    var z = 0.14;
    var sway = 0.1 * wag;
    switch (tail) {
      case 'up':
        x = -1.05 - paw * 0.35;
        z = 0.16;
        break;
      case 'curl':
        x = -0.35;
        z = -0.12;
        break;
      case 'wag':
        x = -0.12 - paw * 0.42;
        z = 0.1;
        sway = 0.28 * wag;
        break;
      case 'swish':
        x = -0.1;
        z = 0.14;
        sway = 0.42 * wag;
        break;
      case 'droop':
        x = 0.22;
        z = 0.05;
        sway = 0.04;
        break;
      case 'tuck':
        x = 0.35;
        z = -0.2;
        sway = 0.02;
        break;
      default:
        x = 0.15;
        z = 0.25;
    }
    return { x: x, z: z, sway: sway };
  };

  // ---------------------------------------------------------------- 월드 상태
  var world = { pets: [], talk: [], selected: 0, clock: 0, tick: 0, ok: false, race: null, shop: null };
  var rigs = [];
  var rigById = {};
  var selected = 0;
  var focus = false;
  var listening = false;
  var glanceUntil = 0;
  var soundOn = false;
  var labelsOn = true;
  var hudOn = false;
  var talkFx = {};
  var lastTalkSeqs = {};

  function ensureRig(p) {
    if (rigById[p.id]) return rigById[p.id];
    var rig = new Robot(p);
    rigById[p.id] = rig;
    rigs.push(rig);
    return rig;
  }

  function applyWorld(obj, animate) {
    if (!obj || !obj.ok) return;
    world = obj;
    world.talk = obj.talk || [];
    world.race = obj.race || null;
    for (var i = 0; i < obj.pets.length; i++) {
      var p = obj.pets[i];
      var rig = ensureRig(p);
      rig.apply(p, animate !== false && rig.stateId !== -1);
      // 집 단계 — 1 오두막 / 2 2층집 / 3 정원집 / 4 저택
      if (p.role !== 'referee' && p.role !== 'merchant' && houses[p.id] && houses[p.id].setTier) {
        houses[p.id].setTier(p.house || 1);
      }
    }
    selected = obj.selected | 0;
    var sel = rigById[selected];
    if (sel) {
      // 선택한 로봇의 색을 마을 조명에 은은하게 놁인다.
      var a = sel.data.state.accent || [255, 220, 150];
      glowLight.color.setRGB(a[0] / 255, a[1] / 255, a[2] / 255);
    }
    syncTalks(world.talk);
    syncRaceInfo();
    renderHud();
  }

  // ---------------------------------------------------------------- 자산 HUD
  function escHtml(s) {
    return String(s === undefined || s === null ? '' : s)
      .replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
  }

  function renderHud() {
    if (!hudOn) return;
    var rowsEl = document.getElementById('hud-rows');
    if (!rowsEl) return;
    var list = (world.pets || []).slice().sort(function (a, b) {
      return (b.worth || 0) - (a.worth || 0);
    });
    var html = '';
    for (var i = 0; i < list.length; i++) {
      var p = list[i];
      var badge = p.role === 'referee' ? '심판 ' : (p.role === 'merchant' ? '상인 ' : '');
      var rec = p.races > 0 ? (p.wins + '승/' + p.races + '전') : '—';
      html += '<div class="row"><span class="nm">' + escHtml(badge + p.name) + '</span>'
        + '<span class="mn">' + escHtml(moneyText(p.money)) + '</span>'
        + '<span class="dt">' + escHtml((p.houseName || '오두막') + ' · ' + (p.gearName || '없음') + ' · ' + rec) + '</span></div>';
    }
    rowsEl.innerHTML = html;
    var head = document.getElementById('hud-head');
    if (head) head.textContent = '💰 마을 자산 ' + moneyText(world.totalWorth || 0);
    var foot = document.getElementById('hud-foot');
    if (foot) {
      var r = world.race;
      var raceTxt = r
        ? (r.phase === 'done' ? r.note : (r.aName + ' vs ' + r.bName + ' · ' +
            Math.round(Math.max(r.progressA || 0, r.progressB || 0) * 100) + '%'))
        : '아직 없음';
      foot.textContent = '경기 ' + (world.racesRun || 0) + '회 · 상점 매출 '
        + moneyText((world.shop && world.shop.revenue) || 0) + ' · ' + raceTxt;
    }
  }

  function setHud(on) {
    hudOn = !!on;
    var el = document.getElementById('hud');
    if (el) el.hidden = !hudOn;
    renderHud();
  }

  // ---------------------------------------------------------------- 트랙 내기 중계
  var raceSeen = { seq: -1, phase: '' };

  function syncRaceInfo() {
    var r = world.race;
    if (!r) {
      raceSeen.seq = -1;
      raceSeen.phase = '';
      return;
    }
    if (r.seq === raceSeen.seq && r.phase === raceSeen.phase) return;
    raceSeen.seq = r.seq;
    raceSeen.phase = r.phase;
    var pa = rigById[r.aId];
    var pb = rigById[r.bId];
    if (r.phase === 'call') {
      var prop = r.proposer === 0 ? pa : pb;
      var other = r.proposer === 0 ? pb : pa;
      if (prop) prop.say('트랙 내기 한 판 할래?', 2600);
      if (other) {
        setTimeout(function () {
          other.say('콜!', 2200);
        }, 800);
      }
      playChirp();
    } else if (r.phase === 'run') {
      if (pa) pa.say('출발!', 1700);
      if (pb) pb.say('출발!', 1700);
    } else if (r.phase === 'done') {
      var win = rigById[r.winnerId];
      var lose = r.winnerId === r.aId ? pb : pa;
      if (win) win.say(r.note, 3600);
      if (lose) lose.say('아쉽다…', 2400);
    }
  }

  // ---------------------------------------------------------------- 신호 대화 연출
  function arcPoint(p0, p1, s, lift) {
    var mid = p0.clone().lerp(p1, 0.5);
    mid.y += lift;
    var a = p0.clone().lerp(mid, s);
    var b = mid.clone().lerp(p1, s);
    return a.lerp(b, s);
  }

  function syncTalks(talks) {
    var alive = {};
    for (var i = 0; i < talks.length; i++) {
      var t = talks[i];
      alive[t.seq] = true;
      if (!talkFx[t.seq]) talkFx[t.seq] = makeTalkFx(t);
      if (!lastTalkSeqs[t.seq]) {
        lastTalkSeqs[t.seq] = true;
        // 새 대화 — 안테나 비프를 실제로 울린다(소리 켠 경우만).
        var span = Math.max(1.2, t.span || 4.2);
        playSignal(t.signalPattern, t.signalTone, 0.05);
        playSignal(t.replyPattern, t.replyTone, Math.min(span * 0.55, 2.6) / 1);
      }
    }
    for (var k in talkFx) {
      if (!alive[k]) {
        var fx = talkFx[k];
        if (fx.parent) scene.remove(fx.parent);
        delete talkFx[k];
      }
    }
    for (var k2 in lastTalkSeqs) {
      if (!alive[k2]) delete lastTalkSeqs[k2];
    }
  }

  function makeTalkFx(t) {
    var g = new T.Group();
    var orbColor = new T.Color(0xfff0b0);
    function makeOrb(color) {
      var m = new T.Mesh(
        sphereGeo(0.045),
        new T.MeshBasicMaterial({ color: color, transparent: true, opacity: 0.95 })
      );
      var halo = new T.Mesh(
        sphereGeo(0.09),
        new T.MeshBasicMaterial({ color: color, transparent: true, opacity: 0.22 })
      );
      m.add(halo);
      g.add(m);
      return m;
    }
    var outOrb = makeOrb(0xfff2b8);
    var inOrb = makeOrb(0xc9e9ff);
    var lineGeo = new T.BufferGeometry();
    var pts = new Float32Array(3 * 28);
    lineGeo.setAttribute('position', new T.BufferAttribute(pts, 3));
    var line = new T.Line(lineGeo, new T.LineBasicMaterial({
      color: 0xffe9a0, transparent: true, opacity: 0.0, blending: T.AdditiveBlending
    }));
    g.add(line);
    var ringMesh = new T.Mesh(
      new T.RingGeometry(0.16, 0.24, 28),
      new T.MeshBasicMaterial({
        color: 0xffe0a0, transparent: true, opacity: 0, side: T.DoubleSide,
        blending: T.AdditiveBlending, depthWrite: false
      })
    );
    ringMesh.rotation.x = -Math.PI / 2;
    g.add(ringMesh);
    var glyphColorHex = '#e8a93c';
    var sTex = glyphTexture(SIGNAL_GLYPH[t.signalGlyph] || 'note', glyphColorHex);
    var rTex = glyphTexture(SIGNAL_GLYPH[t.replyGlyph] || 'note', '#3f86bd');
    var sSprite = new T.Sprite(new T.SpriteMaterial({ map: sTex, transparent: true, depthWrite: false }));
    sSprite.scale.set(0.64, 0.64, 1);
    var rSprite = new T.Sprite(new T.SpriteMaterial({ map: rTex, transparent: true, depthWrite: false }));
    rSprite.scale.set(0.54, 0.54, 1);
    g.add(sSprite);
    g.add(rSprite);
    scene.add(g);
    return {
      parent: g, line: line, linePts: pts, outOrb: outOrb, inOrb: inOrb, ring: ringMesh,
      sSprite: sSprite, rSprite: rSprite, seq: t.seq, born: performance.now()
    };
  }

  function updateTalkFx(dt, now) {
    var talks = world.talk || [];
    for (var i = 0; i < talks.length; i++) {
      var t = talks[i];
      var fx = talkFx[t.seq];
      var a = rigById[t.fromId];
      var b = rigById[t.toId];
      if (!fx || !a || !b) continue;
      var p0 = a.tipWorld(new T.Vector3());
      var p1 = b.headWorld(new T.Vector3());
      p1.y += 0.42; // 머리 위 허공 — 머리 모델에 가리지 않게
      var s0 = 0.42;
      var s1 = 0.75;
      var prog = clamp((now - fx.born) / (Math.max(1.2, t.span) * 1000), 0, 1);
      // 송신 파동
      if (prog < s0) {
        var u = prog / s0;
        fx.outOrb.visible = true;
        fx.inOrb.visible = false;
        fx.outOrb.position.copy(arcPoint(p0, p1, u, 0.55));
        fx.outOrb.scale.setScalar(0.7 + Math.sin(u * Math.PI) * 0.7);
        fx.outOrb.material.opacity = 0.95;
        drawLine(fx, p0, p1, u, 0.55, 0.55);
        a.signalGlow = 1;
      } else if (prog < s1) {
        var v = (prog - s0) / (s1 - s0);
        fx.outOrb.visible = false;
        fx.inOrb.visible = true;
        // 수신 로봇 머리에서 잠깐 머무는 반짝임 → 답신 시작
        fx.inOrb.position.copy(p1);
        fx.inOrb.position.y += 0.06 + Math.sin(v * Math.PI) * 0.12;
        fx.inOrb.scale.setScalar(0.6 + Math.sin(v * Math.PI) * 0.8);
        fx.inOrb.material.opacity = 0.9;
        drawLine(fx, p0, p1, 1, 0.55, 0.18 * (1 - v));
        b.signalGlow = 1;
        fx.ring.material.opacity = Math.sin(v * Math.PI) * 0.55;
        fx.ring.scale.setScalar(1 + v * 1.6);
        fx.ring.position.set((p0.x + p1.x) / 2, 0.05, (p0.z + p1.z) / 2);
      } else {
        var w = (prog - s1) / (1 - s1);
        fx.outOrb.visible = false;
        fx.inOrb.visible = true;
        fx.inOrb.position.copy(arcPoint(p1, p0, w, 0.5));
        fx.inOrb.scale.setScalar(0.75 + Math.sin(w * Math.PI) * 0.5);
        fx.inOrb.material.opacity = 0.9 * (1 - w * 0.6);
        drawLine(fx, p1, p0, w, 0.5, 0.5 * (1 - w));
        fx.ring.material.opacity = 0;
        b.signalGlow = 0.8;
      }
      fx.outOrb.scale.setScalar(fx.outOrb.visible ? fx.outOrb.scale.x : 1);
      a.signalGlow = Math.max(0, (a.signalGlow || 0) - dt * 2.4);
      b.signalGlow = Math.max(0, (b.signalGlow || 0) - dt * 2.4);

      // 머리 위 기호 — 사람 말풍선 대신 짧은 신호 아이콘만.
      var hp = a.headWorld(new T.Vector3());
      hp.y += 0.72 + Math.sin(prog * Math.PI) * 0.1;
      fx.sSprite.position.copy(hp);
      fx.sSprite.material.opacity = clamp(Math.sin(clamp(prog / 0.5, 0, 1) * Math.PI * 0.9), 0, 1);
      fx.sSprite.material.rotation = Math.sin(prog * 3) * 0.12;
      var hp2 = b.headWorld(new T.Vector3());
      hp2.y += 0.72 + Math.sin(prog * Math.PI) * 0.1;
      fx.rSprite.position.copy(hp2);
      var rp = clamp((prog - 0.45) / 0.4, 0, 1);
      fx.rSprite.material.opacity = Math.sin(rp * Math.PI) * 0.95;
      fx.rSprite.material.rotation = Math.sin(prog * 3 + 1) * 0.12;
      if (prog > 0.98) {
        var fade = clamp(1 - (prog - 0.98) / 0.02, 0, 1);
        fx.sSprite.material.opacity *= fade;
        fx.rSprite.material.opacity *= fade;
      }
    }
    // 대화 중인 로봇의 안테나 램프는 밝게
    for (var r = 0; r < rigs.length; r++) {
      var rig = rigs[r];
      if (rig.signalGlow) {
        for (var ti = 0; ti < rig.tips.length; ti++) {
          rig.tips[ti].scale.setScalar(1 + rig.signalGlow * 1.1);
        }
      }
    }
  }

  function drawLine(fx, from, to, s, lift, alpha) {
    var n = 28;
    for (var i = 0; i < n; i++) {
      var u = (i / (n - 1)) * clamp(s, 0, 1);
      var p = arcPoint(from, to, u, lift);
      fx.linePts[i * 3] = p.x;
      fx.linePts[i * 3 + 1] = p.y;
      fx.linePts[i * 3 + 2] = p.z;
    }
    fx.line.geometry.attributes.position.needsUpdate = true;
    fx.line.material.opacity = alpha;
  }

  // ---------------------------------------------------------------- 상태 이펙트
  var effects = [];
  function spawnEffect(rig, kind, colorHex) {
    var tex = glyphTexture(GLYPH_BY_EFFECT[kind] || 'note', colorHex || '#ffd27a');
    var sp = new T.Sprite(new T.SpriteMaterial({ map: tex, transparent: true, depthWrite: false }));
    var base = rig.headWorld(new T.Vector3());
    sp.position.set(base.x + (Math.random() - 0.5) * 0.3, base.y + 0.35, base.z + (Math.random() - 0.5) * 0.2);
    var sc = 0.16 + Math.random() * 0.1;
    sp.scale.set(sc, sc, 1);
    scene.add(sp);
    effects.push({ sprite: sp, life: 0, ttl: 1.6 + Math.random() * 1.2, vy: 0.32 + Math.random() * 0.2, sc: sc });
  }
  function updateEffects(dt) {
    for (var i = effects.length - 1; i >= 0; i--) {
      var e = effects[i];
      e.life += dt;
      e.sprite.position.y += e.vy * dt;
      var k = e.life / e.ttl;
      e.sprite.material.opacity = k < 0.2 ? k / 0.2 : (k > 0.65 ? (1 - k) / 0.35 : 1);
      e.sprite.position.x += Math.sin(e.life * 3 + i) * 0.02 * dt * 10;
      if (k >= 1) {
        scene.remove(e.sprite);
        e.sprite.material.dispose();
        effects.splice(i, 1);
      }
    }
  }

  // ---------------------------------------------------------------- 소리 (Web Audio)
  var audio = { ctx: null, master: null };
  function ensureAudio() {
    if (!audio.ctx) {
      var AC = window.AudioContext || window.webkitAudioContext;
      if (!AC) return null;
      try {
        audio.ctx = new AC();
        audio.master = audio.ctx.createGain();
        audio.master.gain.value = 0.16;
        audio.master.connect(audio.ctx.destination);
      } catch (e) {
        return null;
      }
    }
    if (audio.ctx.state === 'suspended') {
      audio.ctx.resume();
    }
    return audio.ctx;
  }
  function beep(freq, start, dur, type, gain) {
    var ctx = audio.ctx;
    var o = ctx.createOscillator();
    var g = ctx.createGain();
    o.type = type || 'sine';
    o.frequency.setValueAtTime(freq, start);
    o.frequency.exponentialRampToValueAtTime(Math.max(60, freq * 0.92), start + dur);
    g.gain.setValueAtTime(0.0001, start);
    g.gain.exponentialRampToValueAtTime(gain || 0.9, start + 0.012);
    g.gain.exponentialRampToValueAtTime(0.0001, start + dur);
    o.connect(g);
    g.connect(audio.master);
    o.start(start);
    o.stop(start + dur + 0.02);
  }
  function playPattern(pattern, tone, delay) {
    if (!soundOn) return;
    var ctx = ensureAudio();
    if (!ctx || !pattern || !pattern.length) return;
    var base = 250 + clamp(tone || 0.5, 0, 1) * 560;
    var t = ctx.currentTime + (delay || 0.02);
    for (var i = 0; i < pattern.length; i++) {
      var ratio = pattern[i][0];
      var dur = pattern[i][1];
      if (!dur || dur <= 0) continue;
      beep(base * ratio, t, dur, i % 2 ? 'triangle' : 'sine', 0.5);
      t += dur * 0.92;
    }
  }
  function playSignal(pattern, tone, delay) {
    playPattern(pattern, tone, delay || 0.05);
  }
  function playTap() {
    if (!soundOn) return;
    var ctx = ensureAudio();
    if (!ctx) return;
    var t = ctx.currentTime + 0.01;
    beep(720, t, 0.07, 'triangle', 0.35);
    beep(1080, t + 0.07, 0.09, 'sine', 0.3);
  }
  function playListen() {
    if (!soundOn) return;
    var ctx = ensureAudio();
    if (!ctx) return;
    var t = ctx.currentTime + 0.02;
    beep(520, t, 0.08, 'sine', 0.3);
    beep(660, t + 0.08, 0.08, 'sine', 0.3);
    beep(880, t + 0.16, 0.12, 'triangle', 0.3);
  }
  // 사용자가 말을 걸었을 때 10마리가 짧게 화답하는 소리
  function playChirp() {
    if (!soundOn) return;
    var ctx = ensureAudio();
    if (!ctx) return;
    var t = ctx.currentTime + 0.02;
    beep(700, t, 0.06, 'triangle', 0.28);
    beep(940, t + 0.06, 0.07, 'sine', 0.26);
    beep(1240, t + 0.13, 0.1, 'triangle', 0.22);
  }
  function setSound(on) {
    soundOn = !!on;
    if (soundOn) {
      ensureAudio();
      if (soundBtn) {
        soundBtn.classList.add('on');
        soundBtn.textContent = '🔊';
        soundBtn.setAttribute('aria-label', '소리 끄기');
      }
      playListen();
    } else {
      if (soundBtn) {
        soundBtn.classList.remove('on');
        soundBtn.textContent = '🔇';
        soundBtn.setAttribute('aria-label', '소리 켜기');
      }
    }
  }
  if (soundBtn) {
    soundBtn.addEventListener('click', function (e) {
      e.stopPropagation();
      setSound(!soundOn);
    });
  }

  // ---------------------------------------------------------------- 카메라 조작
  // 기본은 마을 가운데를 살짝 내려다보는 근접 시야. '월드' 버튼을 누르면
  // 마을 전체(집 10채 + 공원 + 놀이터)가 한눈에 들어오는 자리로 돌아간다.
  var cam = { yaw: 0.02, pitch: 0.62, dist: 23.0, targetYaw: 0.02, targetPitch: 0.62, targetDist: 23.0 };
  var HOME_CAM = { dist: 23.0, pitch: 0.62, look: new T.Vector3(0, 0.45, 0.6) };
  var TRACK_LOOK = new T.Vector3(-13.6, 0.6, 0.0);
  var SHOP_LOOK = new T.Vector3(12.8, 0.7, 0.0);
  var raceViewOn = false;
  var lookAt = new T.Vector3(0, 0.45, 0.6);
  var lookTarget = new T.Vector3(0, 0.45, 0.6);
  var wasFocus = false;
  var debugHold = false;
  var pointers = {};
  var pointerCount = 0;
  var pinchStart = 0;
  var pinchDist = 0;
  var downAt = 0;
  var moved = 0;
  var downX = 0;
  var downY = 0;

  function canvasPoint(ev) {
    var r = canvas.getBoundingClientRect();
    return {
      x: (ev.clientX - r.left),
      y: (ev.clientY - r.top),
      w: r.width,
      h: r.height
    };
  }

  function onDown(ev) {
    debugHold = false;
    var p = canvasPoint(ev);
    pointers[ev.pointerId] = { x: p.x, y: p.y };
    pointerCount++;
    if (pointerCount === 1) {
      downAt = performance.now();
      downX = ev.clientX;
      downY = ev.clientY;
      moved = 0;
    } else if (pointerCount === 2) {
      var ids = Object.keys(pointers);
      var a = pointers[ids[0]];
      var b = pointers[ids[1]];
      pinchStart = Math.hypot(a.x - b.x, a.y - b.y);
      pinchDist = cam.targetDist;
    }
    if (canvas.setPointerCapture) {
      try { canvas.setPointerCapture(ev.pointerId); } catch (e) { /* ignore */ }
    }
  }

  function onMove(ev) {
    if (!pointers[ev.pointerId]) return;
    var p = canvasPoint(ev);
    var prev = pointers[ev.pointerId];
    pointers[ev.pointerId] = { x: p.x, y: p.y };
    if (pointerCount === 2) {
      var ids = Object.keys(pointers);
      if (ids.length < 2) return;
      var a = pointers[ids[0]];
      var b = pointers[ids[1]];
      var d = Math.hypot(a.x - b.x, a.y - b.y);
      if (pinchStart > 0) {
        cam.targetDist = clamp(pinchDist * (pinchStart / Math.max(1, d)), 2.4, 42.0);
      }
      return;
    }
    var dx = p.x - prev.x;
    var dy = p.y - prev.y;
    moved += Math.abs(dx) + Math.abs(dy);
    cam.targetYaw -= dx * 0.008;
    cam.targetPitch = clamp(cam.targetPitch + dy * 0.006, 0.08, 1.15);
  }

  function onUp(ev) {
    if (pointers[ev.pointerId]) {
      delete pointers[ev.pointerId];
      pointerCount = Math.max(0, pointerCount - 1);
    }
    if (pointerCount === 0) {
      var took = performance.now() - downAt;
      var dist = Math.hypot(ev.clientX - downX, ev.clientY - downY);
      if (took < 500 && dist < 14 && moved < 30) {
        pick(ev);
      }
      pinchStart = 0;
    }
  }

  var raycaster = new T.Raycaster();
  var ndc = new T.Vector2();
  function pick(ev) {
    var r = canvas.getBoundingClientRect();
    ndc.x = ((ev.clientX - r.left) / r.width) * 2 - 1;
    ndc.y = -((ev.clientY - r.top) / r.height) * 2 + 1;
    raycaster.setFromCamera(ndc, camera);
    var hits = raycaster.intersectObjects(scene.children, true);
    for (var i = 0; i < hits.length; i++) {
      var o = hits[i].object;
      while (o) {
        if (o.userData && o.userData.petId !== undefined) {
          selected = o.userData.petId;
          playTap();
          if (window.PetBridge && window.PetBridge.onPetTap) {
            try { window.PetBridge.onPetTap(selected); } catch (e) { /* ignore */ }
          }
          return;
        }
        o = o.parent;
      }
    }
  }

  canvas.addEventListener('pointerdown', onDown);
  canvas.addEventListener('pointermove', onMove);
  canvas.addEventListener('pointerup', onUp);
  canvas.addEventListener('pointercancel', onUp);
  canvas.addEventListener('contextmenu', function (e) { e.preventDefault(); });

  function updateCamera(dt) {
    var sel = rigById[selected];
    var racing = !!(world.race && world.race.phase !== 'done');
    if (racing !== raceViewOn) {
      raceViewOn = racing;
      if (!focus && !debugHold) {
        // 경기가 열리면 시선이 트랙으로, 끝나면 마을로 돌아온다.
        cam.targetYaw = racing ? 1.24 : 0.02;
        cam.targetPitch = racing ? 0.5 : HOME_CAM.pitch;
        cam.targetDist = racing ? 17.0 : HOME_CAM.dist;
      }
    }
    if (!debugHold) {
      if (focus && sel) {
        // 집중 모드 — 선택한 로봇을 부드럽게 따라간다.
        lookTarget.set(sel.cur.x, 0.85, sel.cur.z);
        cam.targetDist = 3.2;
        cam.targetPitch = Math.min(cam.targetPitch, 0.5);
        // 집에서 쉬는 로봇은 집에 가려지지 않게 마을 쪽에서 바라본다.
        if (!wasFocus && sel.data && sel.data.atHome) {
          cam.targetYaw = Math.atan2(-sel.cur.x, -sel.cur.z);
        }
      } else if (racing) {
        lookTarget.copy(TRACK_LOOK);
      } else {
        // 월드 버튼/전체 시야 — 마을 전체가 한눈에 들어오는 자리로 돌아간다.
        lookTarget.copy(HOME_CAM.look);
        if (wasFocus) {
          cam.targetDist = HOME_CAM.dist;
          cam.targetPitch = Math.max(cam.targetPitch, HOME_CAM.pitch);
        }
      }
      wasFocus = focus;
    }
    cam.yaw = approach(cam.yaw, cam.targetYaw, 8, dt);
    cam.pitch = approach(cam.pitch, cam.targetPitch, 8, dt);
    cam.dist = approach(cam.dist, cam.targetDist, 6, dt);
    lookAt.x = approach(lookAt.x, lookTarget.x, 6, dt);
    lookAt.y = approach(lookAt.y, lookTarget.y, 6, dt);
    lookAt.z = approach(lookAt.z, lookTarget.z, 6, dt);
    var cp = Math.cos(cam.pitch);
    camera.position.set(
      lookAt.x + Math.sin(cam.yaw) * cp * cam.dist,
      lookAt.y + Math.sin(cam.pitch) * cam.dist + 0.4,
      lookAt.z + Math.cos(cam.yaw) * cp * cam.dist
    );
    camera.lookAt(lookAt);
  }

  // ---------------------------------------------------------------- 크기/루프
  function resize() {
    var w = stage.clientWidth || window.innerWidth;
    var h = stage.clientHeight || window.innerHeight;
    renderer.setSize(w, h, false);
    camera.aspect = w / Math.max(1, h);
    camera.updateProjectionMatrix();
  }
  window.addEventListener('resize', resize);
  window.addEventListener('orientationchange', function () { setTimeout(resize, 120); });

  var last = 0;
  var villageClock = 0;
  var paused = false;

  /** 분수 물결·회전판·집 램프 — 마을의 잔잔한 움직임. */
  function villageTick(now, dt) {
    villageClock += dt;
    var t = villageClock;
    if (fountain.userData.jet) fountain.userData.jet.scale.y = 1 + Math.sin(t * 2.4) * 0.08;
    var ripples = fountain.userData.ripples || [];
    for (var r = 0; r < ripples.length; r++) {
      var k = ((t * 0.3 + r * 0.5) % 1);
      ripples[r].scale.setScalar(0.7 + k * 1.6);
      ripples[r].material.opacity = 0.55 * (1 - k);
    }
    if (playground.userData.spin) playground.userData.spin.rotation.y = t * 0.25;
    for (var h = 0; h < houses.length; h++) {
      var ho = houses[h];
      var owner = rigById[h];
      var on = !!(owner && owner.data && owner.data.atHome);
      var target = on ? 2.6 : 0.7;
      ho.lampMat.emissiveIntensity += (target - ho.lampMat.emissiveIntensity) * Math.min(1, dt * 3);
      var pulse = on ? 0.72 + 0.28 * Math.sin(t * 1.9 + h * 1.7) : 0;
      var halo = on ? 0.26 * pulse : 0;
      ho.halo.material.opacity += (halo - ho.halo.material.opacity) * Math.min(1, dt * 3);
      ho.doorGlow.material.opacity += ((on ? 0.72 : 0.35) - ho.doorGlow.material.opacity) * Math.min(1, dt * 3);
    }
  }

  function frame(now) {
    requestAnimationFrame(frame);
    var dt = last ? Math.min(0.06, (now - last) / 1000) : 0.016;
    last = now;
    if (paused) {
      renderer.render(scene, camera);
      return;
    }
    var looks = listening || now < glanceUntil;
    for (var i = 0; i < rigs.length; i++) {
      var rig = rigs[i];
      var talk = null;
      var other = null;
      for (var t = 0; t < world.talk.length; t++) {
        var ex = world.talk[t];
        if (ex.fromId === rig.id || ex.toId === rig.id) {
          talk = ex;
          var oid = ex.fromId === rig.id ? ex.toId : ex.fromId;
          var o = rigById[oid];
          if (o) other = { x: o.cur.x, z: o.cur.z };
          break;
        }
      }
      rig.update(dt, now, rig.id === selected, talk, other, looks);
      // 집에서 쉬는 로봇 머리 위로 잠깐씩 zzz
      if (rig.data && rig.data.atHome) {
        rig.nextRest = (rig.nextRest === undefined ? 1.2 : rig.nextRest) - dt;
        if (rig.nextRest <= 0) {
          spawnEffect(rig, 'zzz', '#ffe6b0');
          rig.nextRest = 2.2 + Math.random() * 1.8;
        }
      }
      // 감정 이펙트 — 가끔 머리 위로
      if (rig.data && rig.data.state) {
        rig.nextEffect -= dt;
        if (rig.nextEffect <= 0) {
          var st = rig.data.state;
          var count = Math.max(1, Math.min(3, st.face.effectCount || 1));
          var kind = st.face.effect || 'none';
          if (kind !== 'none') {
            var hex = css(st.accent);
            for (var c = 0; c < count; c++) spawnEffect(rig, kind, hex);
          }
          rig.nextEffect = 1.4 + Math.random() * 1.6;
        }
      }
    }
    updateTalkFx(dt, now);
    updateEffects(dt);
    updateCamera(dt);
    villageTick(now, dt);
    // 듣는 중 파동
    if (listening && rigById[selected]) {
      listenRing(now);
    }
    renderer.render(scene, camera);
  }

  var nextListenRing = 0;
  function listenRing(now) {
    if (now < nextListenRing) return;
    nextListenRing = now + 900;
    var sel = rigById[selected];
    if (!sel) return;
    var ringMesh = new (function () {
      return new T.Mesh(
        new T.RingGeometry(0.3, 0.36, 32),
        new T.MeshBasicMaterial({ color: 0xffd98a, transparent: true, opacity: 0.5, side: T.DoubleSide, depthWrite: false })
      );
    })();
    ringMesh.rotation.x = -Math.PI / 2;
    ringMesh.position.set(sel.cur.x, 0.04, sel.cur.z);
    scene.add(ringMesh);
    var t0 = now;
    (function wave() {
      var k = (performance.now() - t0) / 1100;
      if (k >= 1) {
        scene.remove(ringMesh);
        ringMesh.geometry.dispose();
        ringMesh.material.dispose();
        return;
      }
      ringMesh.scale.setScalar(1 + k * 3.2);
      ringMesh.material.opacity = 0.5 * (1 - k);
      requestAnimationFrame(wave);
    })();
  }

  // ---------------------------------------------------------------- 바깥 API
  function bridgeReady() {
    if (window.PetBridge && window.PetBridge.onReady) {
      try { window.PetBridge.onReady(); } catch (e) { /* ignore */ }
    }
  }

  window.RustPet = {
    setWorld: function (obj, animate) { applyWorld(obj, animate); },
    setWorldJson: function (text, animate) {
      try { applyWorld(JSON.parse(text), animate); } catch (e) { /* bad json */ }
    },
    setFocus: function (v) { focus = !!v; debugHold = false; },
    pause: function (v) { paused = !!v; },
    setListening: function (v) {
      listening = !!v;
      if (listening) {
        glanceUntil = performance.now() + 1500;
        playListen();
      }
    },
    glance: function () {
      glanceUntil = performance.now() + 1600;
      playChirp();
    },
    setSound: function (v) { setSound(v); },
    setSilent: function () { setSound(false); },
    // 자산 패널(마을 12마리의 보유 금액·집 단계·장비·전적)
    setHud: function (v) { setHud(v); },
    isHud: function () { return hudOn; },
    // 머리 위 이름·금액 표
    setLabels: function (v) {
      labelsOn = !!v;
      for (var i = 0; i < rigs.length; i++) rigs[i].label.visible = labelsOn;
    },
    // 시선을 트랙(경기)·상점으로 옮겨 본다.
    lookTrack: function () { focus = false; debugHold = false; cam.targetYaw = 1.24; cam.targetPitch = 0.5; cam.targetDist = 17.0; lookTarget.copy(TRACK_LOOK); },
    lookShop: function () { focus = false; debugHold = false; cam.targetYaw = -1.24; cam.targetPitch = 0.5; cam.targetDist = 14.0; lookTarget.copy(SHOP_LOOK); },
    lookVillage: function () { focus = false; debugHold = false; cam.targetYaw = 0.02; cam.targetPitch = HOME_CAM.pitch; cam.targetDist = HOME_CAM.dist; lookTarget.copy(HOME_CAM.look); },
    // 말풍선(검증용)
    say: function (id, text, ms) {
      var rig = rigById[id | 0];
      if (rig) rig.say(text, ms || 2400);
    },
    select: function (i) {
      selected = i | 0;
      var sel = rigById[selected];
      if (sel) {
        var a = sel.data.state.accent || [255, 220, 150];
        glowLight.color.setRGB(a[0] / 255, a[1] / 255, a[2] / 255);
      }
    },
    isReady: function () { return true; },
    // 검증용(개발): 카메라를 직접 옮겨 한 마리를 크게 본다.
    debugCam: function (yaw, pitch, dist, tx, ty, tz) {
      cam.targetYaw = cam.yaw = yaw;
      cam.targetPitch = cam.pitch = pitch;
      cam.targetDist = cam.dist = dist;
      lookAt.set(tx, ty, tz);
      lookTarget.set(tx, ty, tz);
      focus = false;
      debugHold = true;
    },
    info: function () {
      var home = 0;
      for (var i = 0; i < rigs.length; i++) if (rigs[i].data && rigs[i].data.atHome) home++;
      return {
        pets: rigs.length,
        houses: houses.length,
        atHome: home,
        hud: hudOn,
        labels: labelsOn,
        race: world.race ? {
          seq: world.race.seq, phase: world.race.phase,
          a: world.race.aName, b: world.race.bName,
          pa: Math.round(world.race.progressA * 100),
          pb: Math.round(world.race.progressB * 100),
          bets: world.race.bets ? world.race.bets.length : 0
        } : null,
        shop: world.shop || null,
        racesRun: world.racesRun || 0,
        totalWorth: world.totalWorth || 0,
        money: (world.pets || []).map(function (p) { return [p.name, p.money, p.house, p.gear]; }),
        talks: world.talk.length,
        selected: selected,
        sound: soundOn,
        radius: WORLD_R,
        focus: focus,
        camDist: Math.round(cam.dist * 10) / 10,
        look: [Math.round(lookAt.x * 10) / 10, Math.round(lookAt.z * 10) / 10],
        at: rigs.map(function (r) {
          return [r.id, Math.round(r.cur.x * 10) / 10, Math.round(r.cur.z * 10) / 10,
            r.data && r.data.atHome ? 1 : 0];
        }),
        calls: renderer.info.render.calls,
        triangles: renderer.info.render.triangles,
        fx: (function () {
          var out = [];
          for (var k in talkFx) {
            var f = talkFx[k];
            out.push({
              seq: f.seq,
              orb: [Math.round(f.outOrb.position.x * 10) / 10, Math.round(f.outOrb.position.y * 10) / 10,
                Math.round(f.outOrb.position.z * 10) / 10],
              ov: f.outOrb.visible, iv: f.inOrb.visible,
              oo: Math.round(f.outOrb.material.opacity * 100) / 100,
              sos: Math.round(f.sSprite.material.opacity * 100) / 100
            });
          }
          return out;
        })()
      };
    }
  };

  resize();
  requestAnimationFrame(frame);
  bridgeReady();
})();
