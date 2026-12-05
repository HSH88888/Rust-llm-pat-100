/*!
 * 러스트 펫 100 — Three.js 3D 로봇 월드 (v1.1.0)
 *
 * · 10마리 월-E풍 로봇을 실제 3D 지오메트리로 조립한다.
 * · 러스트 엔진(world.rs)이 내려준 스냅샷을 60fps 로 보간해 움직인다.
 * · 로봇끼리 만나면 안테나 LED 로 짧은 기계 신호(비프)를 주고받는다.
 *   신호 표기와 비프 패턴은 엔진의 signals.rs 사전과 같다.
 * · 외부 파일·인터넷 없이 동작한다(음원 파일 0B, Web Audio 합성).
 */
(function () {
  'use strict';

  var T = window.THREE;
  var stage = document.getElementById('stage');
  var frameEl = document.getElementById('frame');
  var canvas = document.getElementById('gl');
  var hintEl = document.getElementById('hint');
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
  var BG = new T.Color(0xf3e0c0);
  scene.background = BG;
  scene.fog = new T.Fog(0xf1dcba, 12, 22);

  var camera = new T.PerspectiveCamera(42, 1, 0.1, 80);
  camera.position.set(0, 3.6, 7.8);

  // 따뜻한 배경 그라데이션 — 위는 크림, 아래는 살짝 깊은 모래색
  (function backdrop() {
    var c = document.createElement('canvas');
    c.width = 8;
    c.height = 256;
    var g = c.getContext('2d');
    var gr = g.createLinearGradient(0, 0, 0, 256);
    gr.addColorStop(0, '#fff8ea');
    gr.addColorStop(0.45, '#fbeccf');
    gr.addColorStop(0.72, '#f0d9b4');
    gr.addColorStop(1, '#e4c69c');
    g.fillStyle = gr;
    g.fillRect(0, 0, 8, 256);
    var tex = new T.CanvasTexture(c);
    var dome = new T.Mesh(
      new T.SphereGeometry(40, 24, 16),
      new T.MeshBasicMaterial({ map: tex, side: T.BackSide, fog: false })
    );
    scene.add(dome);
  })();

  // ---------------------------------------------------------------- 조명
  var hemi = new T.HemisphereLight(0xffeed2, 0x3a3350, 0.6);
  scene.add(hemi);
  var key = new T.DirectionalLight(0xfff6e2, 1.0);
  key.position.set(2.6, 5.6, 3.6);
  key.castShadow = true;
  key.shadow.mapSize.set(1024, 1024);
  key.shadow.camera.left = -4.6;
  key.shadow.camera.right = 4.6;
  key.shadow.camera.top = 4.6;
  key.shadow.camera.bottom = -4.6;
  key.shadow.camera.near = 0.6;
  key.shadow.camera.far = 18;
  key.shadow.bias = -0.0009;
  key.shadow.radius = 2;
  scene.add(key);
  var fill = new T.DirectionalLight(0xb9cdff, 0.42);
  fill.position.set(-3.4, 2.4, -2.6);
  scene.add(fill);
  var warm = new T.DirectionalLight(0xffb267, 0.5);
  warm.position.set(-1.2, 1.8, -4.2);
  scene.add(warm);
  var glowLight = new T.PointLight(0xffd27a, 0.6, 10);
  glowLight.position.set(0, 1.8, 2.6);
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

  // ---------------------------------------------------------------- 바닥
  var floorCanvas = document.createElement('canvas');
  floorCanvas.width = 512;
  floorCanvas.height = 512;
  var floorTex = new T.CanvasTexture(floorCanvas);
  var floorMesh = new T.Mesh(
    new T.CircleGeometry(3.02, 72),
    new T.MeshStandardMaterial({ color: 0xbcb4a8, map: floorTex, roughness: 0.95, metalness: 0.02 })
  );
  floorMesh.rotation.x = -Math.PI / 2;
  floorMesh.receiveShadow = true;
  scene.add(floorMesh);

  var rim = new T.Mesh(
    new T.RingGeometry(2.99, 3.05, 96),
    new T.MeshBasicMaterial({ color: 0xffd98a, transparent: true, opacity: 0.9, side: T.DoubleSide })
  );
  rim.rotation.x = -Math.PI / 2;
  rim.position.y = 0.004;
  scene.add(rim);

  var floorKey = '';
  function paintFloor(bgRgb, accentRgb) {
    var key = (bgRgb || []).join(',') + '/' + (accentRgb || []).join(',');
    if (key === floorKey) return;
    floorKey = key;
    var g = floorCanvas.getContext('2d');
    var w = floorCanvas.width;
    g.clearRect(0, 0, w, w);
    var base = new T.Color(0xc9ab82).lerp(shade(bgRgb, 0.9), 0.3);
    var mid = base.clone().lerp(shade(accentRgb, 0.72), 0.22);
    var grad = g.createRadialGradient(w / 2, w / 2, w * 0.04, w / 2, w / 2, w * 0.5);
    grad.addColorStop(0, css(base));
    grad.addColorStop(0.62, css(mid));
    grad.addColorStop(1, css(mid.clone().multiplyScalar(0.8)));
    g.fillStyle = grad;
    g.fillRect(0, 0, w, w);
    // 은은한 격자
    g.strokeStyle = 'rgba(96,74,60,0.18)';
    g.lineWidth = 1.6;
    for (var i = 1; i < 18; i++) {
      var p = (i / 16) * w;
      g.beginPath();
      g.moveTo(p, 0);
      g.lineTo(p, w);
      g.stroke();
      g.beginPath();
      g.moveTo(0, p);
      g.lineTo(w, p);
      g.stroke();
    }
    // 가운데 링
    g.strokeStyle = css(shade(accentRgb, 0.95));
    g.globalAlpha = 0.45;
    g.lineWidth = 3;
    g.beginPath();
    g.arc(w / 2, w / 2, w * 0.2, 0, Math.PI * 2);
    g.stroke();
    g.beginPath();
    g.arc(w / 2, w / 2, w * 0.48, 0, Math.PI * 2);
    g.stroke();
    g.globalAlpha = 1;
    floorTex.needsUpdate = true;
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
    scene.add(this.group);
  };

  function castZ(sx) { return sx > 0 ? 0.02 : -0.02; }

  Robot.prototype.apply = function (p, animate) {
    this.data = p;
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
  var world = { pets: [], talk: [], selected: 0, clock: 0, tick: 0, ok: false };
  var rigs = [];
  var rigById = {};
  var selected = 0;
  var focus = false;
  var circle = true;
  var listening = false;
  var glanceUntil = 0;
  var soundOn = false;
  var talkFx = {};
  var lastTalkSeqs = {};

  function setShape(isCircle) {
    circle = !!isCircle;
    var cls = circle ? 'circle' : 'square';
    stage.className = cls;
    frameEl.className = cls;
  }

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
    for (var i = 0; i < obj.pets.length; i++) {
      var p = obj.pets[i];
      var rig = ensureRig(p);
      rig.apply(p, animate !== false && rig.stateId !== -1);
    }
    selected = obj.selected | 0;
    var sel = rigById[selected];
    if (sel) {
      paintFloor(sel.data.state.bg, sel.data.state.accent);
      var a = sel.data.state.accent || [255, 220, 150];
      glowLight.color.setRGB(a[0] / 255, a[1] / 255, a[2] / 255);
      var bg = sel.data.state.bg || [255, 246, 230];
      BG.setRGB(bg[0] / 255, bg[1] / 255, bg[2] / 255);
      scene.fog.color.copy(BG);
    }
    syncTalks(world.talk);
    updateHint();
  }

  function updateHint() {
    if (!world.talk || world.talk.length === 0) {
      hintEl.style.opacity = '0';
      return;
    }
    var t = world.talk[0];
    hintEl.textContent = t.fromName + ' ' + t.signalGlyph + ' ' + t.signalCode +
      '   ⇄   ' + t.toName + ' ' + t.replyGlyph + ' ' + t.replyCode;
    hintEl.style.opacity = '0.7';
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
    sSprite.scale.set(0.56, 0.56, 1);
    var rSprite = new T.Sprite(new T.SpriteMaterial({ map: rTex, transparent: true, depthWrite: false }));
    rSprite.scale.set(0.48, 0.48, 1);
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
  var cam = { yaw: 0.55, pitch: 0.38, dist: 7.6, targetYaw: 0.55, targetPitch: 0.38, targetDist: 7.6 };
  var lookAt = new T.Vector3(0, 0.55, 0);
  var lookTarget = new T.Vector3(0, 0.55, 0);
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
        cam.targetDist = clamp(pinchDist * (pinchStart / Math.max(1, d)), 2.6, 12);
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
    if (focus && sel) {
      lookTarget.set(sel.cur.x, 0.85, sel.cur.z);
      cam.targetDist = 2.9;
      cam.targetPitch = Math.min(cam.targetPitch, 0.5);
    } else {
      lookTarget.set(0, 0.55, 0);
      if (cam.targetDist < 3.6) cam.targetDist = 7.6;
      cam.targetPitch = Math.max(cam.targetPitch, 0.22);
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
  function frame(now) {
    requestAnimationFrame(frame);
    var dt = last ? Math.min(0.06, (now - last) / 1000) : 0.016;
    last = now;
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
    setFocus: function (v) { focus = !!v; },
    setShape: function (v) { setShape(v); },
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
    select: function (i) {
      selected = i | 0;
      var sel = rigById[selected];
      if (sel) paintFloor(sel.data.state.bg, sel.data.state.accent);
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
    },
    info: function () {
      return { pets: rigs.length, talks: world.talk.length, selected: selected, sound: soundOn };
    }
  };

  setShape(true);
  resize();
  requestAnimationFrame(frame);
  bridgeReady();
})();
