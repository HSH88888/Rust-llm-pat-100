package com.hsh88888.rustpet;

import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.Path;

/**
 * 월-E(WALL-E) 스타일 소형 탐사 로봇 한 마리를 그린다.
 *
 * 동물·인간 실루엣(고양이 귀, 털 꼬리, 발가락, 둥근 인형 몸통, 볼터치, ω 입)은 쓰지 않는다.
 * 대신 기계적 매력만으로 표정을 낸다.
 *
 *   · 쌍안경 카메라 헤드 — 금속 렌즈 하우징 2개가 나란히 붙어 있고, 목 관절을 축으로 갸우뚱(tilt)하고
 *     위아래로 쑥 올라갔다 내려온다(bounce·paw). 렌즈 안 LED 눈동자·셔터가 120상태 표정을 낸다.
 *   · 각진 금속 박스 섀시 — 아래는 넓고 위는 좁은 2단 몸통, 가슴 패널에 상태 LED 게이지·심장 표시등,
 *     이음새와 리벳.
 *   · 갑판의 작은 LED 표시창 — 입 대신 기계 표시등이 감정에 맞춰 휘어지고 벌어진다.
 *   · 안테나 — 펫 색에서 뽑은 4가지 형태(채찍/더듬이 2개/작은 접시/볼). 끝 램프가 감정에 맞는 빛과
 *     신호 파형을 낸다.
 *   · 집게 팔 2개 — 관절로 이어진 작은 팔. 기쁘면 번쩍 들고, 지치면 축 늘어진다.
 *   · 하부 캐터필러 — 좌우 무한궤도가 굴러가는 이빨 디테일 + 바닥 그림자.
 *
 * 러스트가 내려준 120상태 파라미터를 기계 부품에 이렇게 대응시킨다.
 *   eye/eyeSize/eyeGap → 렌즈 LED 눈동자·셔터 크기·간격
 *   mouth/mouthOpen/mouthWidth → 갑판 LED 표시창
 *   ear/earAngle  → 안테나 자세(꼿꼿/기움/떨림/처짐/접힘)
 *   tail/tailWag   → 집게 팔 자세(들기/모으기/흔들기/휘젓기/축 늘어짐/접기)와 흔들림 세기
 *   paw            → 팔 까딱임·목 쑥 올리기
 *   cheek          → 옆 램프·김이·물방울
 *   bounce/tremor/spin/tilt → 헤드 업다운·갸우뚱·안테나 신호
 *   color/accent   → 섀시 페인트와 포인트 LED. 안테나 형태는 펫 고유 색에서 뽑아 10마리가 다르다.
 *
 * 3D 월드(작게, 여러 마리)와 집중 보기(크게), 가르치기 미리보기 모두 이 한 함수로 그린다.
 */
public final class PetArt {
    private PetArt() {
    }

    private static final int LENS_GLASS = 0xFF11141A;
    private static final int SEAM = 0xFF2B3038;

    /** 펫 한 마리를 (cx, cy) 중심에 u 단위로 그린다. 발바닥은 cy + 1.62u. */
    public static void draw(Canvas c, Paint fill, Paint line, Paint text, Path path,
                            PetState s, int petColor, int petAccent,
                            float cx, float cy, float u, float alpha, float t) {
        if (s == null || u <= 0f || alpha <= 0.01f) return;

        int paintColor = blend(petColor, rgb(s.color, 0xFFFFC440), 0.58f);
        int accent = blend(petAccent, rgb(s.accent, 0xFFFFEC96), 0.50f);

        int chassis = blend(paintColor, 0xFFBFC5D0, 0.16f);
        int chassisLight = lighten(chassis, 0.32f);
        int chassisDark = darken(chassis, 0.30f);
        int metal = blend(0xFF9BA4B4, chassis, 0.18f);
        int metalDark = blend(0xFF4E5563, darken(chassis, 0.20f), 0.22f);
        int tread = blend(0xFF2E323B, darken(chassis, 0.30f), 0.20f);
        int treadRib = lighten(tread, 0.32f);

        int led = eyeLed(s, accent);
        int signal = signalColor(s, accent);
        int variant = antennaVariant(petColor, petAccent);

        float tiltDeg = clamp(s.tilt, -14f, 14f);
        float open = Math.max(0.10f, PetMath.blinkOpenness(t, Math.max(0.05f, s.blinkRate)));
        float headBob = (float) Math.sin(t * (1.5f + s.breathHz * 1.6f)) * u * 0.035f * (0.4f + s.bounce);
        float headLift = -u * 0.10f * clamp(s.paw, 0f, 1f);

        c.save();
        c.translate(cx, cy);
        if (tiltDeg != 0f) c.rotate(tiltDeg * 0.22f);

        // ---- 바닥 그림자
        fill.setColor(withAlpha(0xFF23262C, 0.13f * alpha));
        c.drawOval(-0.98f * u, 1.42f * u, 0.98f * u, 1.78f * u, fill);

        // ---- 하부 캐터필러
        drawTracks(c, fill, line, path, s, u, t, alpha, tread, treadRib, metal, metalDark);

        // ---- 금속 박스 섀시 + 가슴 패널 + LED 표시창
        drawBody(c, fill, line, path, s, u, t, alpha,
                chassis, chassisLight, chassisDark, metal, metalDark, accent, led);

        // ---- 집게 팔 2개 (몸통 옆 관절에 붙어 바깥으로 뻗는다)
        drawArm(c, fill, line, path, s, u, t, alpha, metal, metalDark, accent, -1);
        drawArm(c, fill, line, path, s, u, t, alpha, metal, metalDark, accent, 1);

        // ---- 목 관절 (한 개의 기둥 + 회전 링)
        line.setStyle(Paint.Style.STROKE);
        line.setStrokeCap(Paint.Cap.ROUND);
        line.setStrokeWidth(0.22f * u);
        line.setColor(withAlpha(metalDark, alpha));
        c.drawLine(0f, -0.72f * u, 0f, -1.28f * u, line);
        line.setStrokeWidth(0.10f * u);
        line.setColor(withAlpha(lighten(metal, 0.30f), 0.85f * alpha));
        c.drawLine(0f, -0.78f * u, 0f, -1.24f * u, line);
        fill.setColor(withAlpha(metal, alpha));
        c.drawOval(-0.24f * u, -0.92f * u, 0.24f * u, -0.78f * u, fill);
        line.setStrokeWidth(0.04f * u);
        line.setColor(withAlpha(metalDark, 0.9f * alpha));
        c.drawOval(-0.24f * u, -0.92f * u, 0.24f * u, -0.78f * u, line);

        // ---- 쌍안경 헤드 (목 관절을 축으로 갸우뚱 + 위아래)
        c.save();
        c.translate(0f, headBob + headLift);
        c.rotate(tiltDeg * 1.5f, 0f, -0.92f * u);
        drawHead(c, fill, line, path, s, u, t, alpha, open,
                metal, metalDark, accent, led, signal, variant);
        c.restore();

        c.restore();
    }

    // ------------------------------------------------------------ 캐터필러

    private static void drawTracks(Canvas c, Paint fill, Paint line, Path path, PetState s,
                                   float u, float t, float alpha,
                                   int tread, int rib, int metal, int metalDark) {
        float speed = 16f + 34f * clamp(s.bounce, 0f, 1f) + 26f * clamp(s.paw, 0f, 1f);
        float spacing = 0.20f * u;
        float roll = (t * speed * u * 0.06f) % spacing;

        for (int side = -1; side <= 1; side += 2) {
            float l = side < 0 ? -1.00f * u : 0.24f * u;
            float r = side < 0 ? -0.24f * u : 1.00f * u;
            float top = 0.78f * u;
            float bot = 1.60f * u;

            // 궤도 본체
            path.reset();
            path.addRoundRect(l, top, r, bot, 0.18f * u, 0.18f * u, Path.Direction.CW);
            fill.setColor(withAlpha(tread, alpha));
            c.drawPath(path, fill);

            // 위쪽 어깨(둥근 머리) 밝게
            fill.setColor(withAlpha(lighten(tread, 0.20f), 0.9f * alpha));
            c.drawOval(l + 0.06f * u, top + 0.02f * u, r - 0.06f * u, top + 0.30f * u, fill);

            // 바퀴 2개
            fill.setColor(withAlpha(metalDark, 0.9f * alpha));
            c.drawCircle((l + r) * 0.36f, bot - 0.16f * u, 0.10f * u, fill);
            c.drawCircle((l + r) * 0.68f, bot - 0.16f * u, 0.10f * u, fill);
            fill.setColor(withAlpha(metal, 0.8f * alpha));
            c.drawCircle((l + r) * 0.36f, bot - 0.16f * u, 0.045f * u, fill);
            c.drawCircle((l + r) * 0.68f, bot - 0.16f * u, 0.045f * u, fill);

            // 무한궤도 이빨 — 굴러가는 느낌
            line.setStyle(Paint.Style.STROKE);
            line.setStrokeWidth(0.045f * u);
            line.setColor(withAlpha(rib, 0.55f * alpha));
            for (float x = l + 0.10f * u + roll; x < r - 0.05f * u; x += spacing) {
                c.drawLine(x, top + 0.12f * u, x, bot - 0.06f * u, line);
            }

            // 궤도 테두리
            path.reset();
            path.addRoundRect(l, top, r, bot, 0.18f * u, 0.18f * u, Path.Direction.CW);
            line.setStyle(Paint.Style.STROKE);
            line.setStrokeWidth(0.05f * u);
            line.setColor(withAlpha(metalDark, 0.85f * alpha));
            c.drawPath(path, line);
        }
    }

    // ------------------------------------------------------------ 몸통

    private static void drawBody(Canvas c, Paint fill, Paint line, Path path, PetState s,
                                 float u, float t, float alpha,
                                 int chassis, int chassisLight, int chassisDark,
                                 int metal, int metalDark, int accent, int led) {
        // 하부 섀시 (아래가 넓다)
        path.reset();
        path.addRoundRect(-0.94f * u, -0.24f * u, 0.94f * u, 1.04f * u, 0.17f * u, 0.17f * u, Path.Direction.CW);
        fill.setColor(withAlpha(chassisDark, alpha));
        c.drawPath(path, fill);
        path.reset();
        path.addRoundRect(-0.94f * u, -0.24f * u, 0.94f * u, 0.98f * u, 0.17f * u, 0.17f * u, Path.Direction.CW);
        fill.setColor(withAlpha(chassis, alpha));
        c.drawPath(path, fill);

        // 위쪽 갑판 (좁은 2단)
        path.reset();
        path.addRoundRect(-0.72f * u, -0.82f * u, 0.72f * u, -0.14f * u, 0.15f * u, 0.15f * u, Path.Direction.CW);
        fill.setColor(withAlpha(chassisDark, alpha));
        c.drawPath(path, fill);
        path.reset();
        path.addRoundRect(-0.72f * u, -0.82f * u, 0.72f * u, -0.22f * u, 0.15f * u, 0.15f * u, Path.Direction.CW);
        fill.setColor(withAlpha(chassisLight, alpha));
        c.drawPath(path, fill);

        // 갑판·섀시 이음새
        line.setStyle(Paint.Style.STROKE);
        line.setStrokeWidth(0.045f * u);
        line.setColor(withAlpha(chassisDark, 0.8f * alpha));
        c.drawLine(-0.74f * u, -0.20f * u, 0.74f * u, -0.20f * u, line);

        // 가슴 패널
        path.reset();
        path.addRoundRect(-0.58f * u, 0.04f * u, 0.58f * u, 0.74f * u, 0.10f * u, 0.10f * u, Path.Direction.CW);
        fill.setColor(withAlpha(lighten(chassis, 0.36f), 0.95f * alpha));
        c.drawPath(path, fill);
        line.setStyle(Paint.Style.STROKE);
        line.setStrokeWidth(0.05f * u);
        line.setColor(withAlpha(chassisDark, 0.85f * alpha));
        c.drawPath(path, line);

        // 패널 리벳 4개
        fill.setColor(withAlpha(metalDark, 0.9f * alpha));
        for (int sx = -1; sx <= 1; sx += 2) {
            for (int sy = 0; sy < 2; sy++) {
                c.drawCircle(sx * 0.44f * u, (0.16f + sy * 0.44f) * u, 0.035f * u, fill);
            }
        }

        // 심장 표시등
        int lamp = blend(accent, 0xFFFF5C7A, 0.55f);
        float pulse = 0.55f + 0.35f * (float) Math.abs(Math.sin(t * (1.4f + s.breathHz * 0.8f)));
        heart(path, 0f, 0.28f * u, 0.13f * u);
        fill.setColor(withAlpha(lamp, pulse * alpha));
        c.drawPath(path, fill);
        heart(path, 0f, 0.28f * u, 0.055f * u);
        fill.setColor(withAlpha(lighten(lamp, 0.6f), 0.7f * alpha));
        c.drawPath(path, fill);

        // 상태 LED 게이지 (기분이 오르면 더 켜진다)
        int lit = 1 + Math.round(clamp(0.35f + s.bounce * 0.8f + s.paw * 0.3f, 0f, 1f) * 2f);
        for (int i = 0; i < 3; i++) {
            float gx = (-0.26f + i * 0.26f) * u;
            float gy = 0.56f * u;
            boolean on = i < lit;
            fill.setColor(withAlpha(on ? led : metalDark, (on ? 0.30f : 0.35f) * alpha));
            c.drawCircle(gx, gy, 0.10f * u, fill);
            fill.setColor(withAlpha(on ? led : metalDark, (on ? 0.95f : 0.45f) * alpha));
            c.drawCircle(gx, gy, 0.055f * u, fill);
        }

        // 바닥 범퍼
        path.reset();
        path.addRoundRect(-0.78f * u, 0.86f * u, 0.78f * u, 0.99f * u, 0.06f * u, 0.06f * u, Path.Direction.CW);
        fill.setColor(withAlpha(metalDark, 0.8f * alpha));
        c.drawPath(path, fill);

        // 갑판 LED 표시창 (입 대신)
        drawMouthDisplay(c, fill, line, path, s, u, t, alpha, led);
    }

    // ------------------------------------------------------------ 갑판 LED 표시창

    private static void drawMouthDisplay(Canvas c, Paint fill, Paint line, Path path, PetState s,
                                         float u, float t, float alpha, int led) {
        float wy = -0.50f * u;
        float hw = 0.30f * u;
        float hh = 0.11f * u;

        // 검은 표시창
        path.reset();
        path.addRoundRect(-hw, wy - hh, hw, wy + hh, 0.05f * u, 0.05f * u, Path.Direction.CW);
        fill.setColor(withAlpha(0xFF1B1F26, alpha));
        c.drawPath(path, fill);
        line.setStyle(Paint.Style.STROKE);
        line.setStrokeWidth(0.035f * u);
        line.setColor(withAlpha(0xFF0E1116, 0.9f * alpha));
        c.drawPath(path, line);

        // 표시창 밖으로 LED 가 새지 않게 자른다
        c.save();
        c.clipPath(path);

        String mouth = s.mouth == null ? "smile" : s.mouth;
        float mw = 0.18f * u * clamp(s.mouthWidth, 0.6f, 1.5f);
        float mo = clamp(s.mouthOpen, 0f, 1f);
        int core = withAlpha(led, 0.95f * alpha);
        int glow = withAlpha(led, 0.28f * alpha);

        switch (mouth) {
            case "open_smile":
            case "grin": {
                float h = 0.035f * u + mo * 0.075f * u;
                fill.setColor(glow);
                c.drawOval(-mw, wy - h * 1.5f, mw, wy + h * 1.7f, fill);
                fill.setColor(core);
                c.drawOval(-mw * 0.92f, wy - h, mw * 0.92f, wy + h, fill);
                break;
            }
            case "small_o": {
                float r = (0.022f + mo * 0.022f) * u;
                fill.setColor(glow);
                c.drawCircle(0f, wy, r * 2.1f, fill);
                fill.setColor(core);
                c.drawCircle(0f, wy, r, fill);
                break;
            }
            case "gasp": {
                float h = 0.035f * u + mo * 0.065f * u;
                fill.setColor(glow);
                c.drawOval(-mw * 1.15f, wy - h * 1.7f, mw * 1.15f, wy + h * 1.7f, fill);
                fill.setColor(core);
                c.drawOval(-mw * 0.80f, wy - h, mw * 0.80f, wy + h, fill);
                break;
            }
            case "yawn": {
                float h = 0.040f * u + mo * 0.070f * u;
                float dim = 0.45f + 0.20f * (float) Math.sin(t * 1.6f);
                fill.setColor(withAlpha(led, dim * alpha));
                c.drawOval(-mw * 0.62f, wy - h, mw * 0.62f, wy + h, fill);
                break;
            }
            case "wavy": {
                path.reset();
                path.moveTo(-mw, wy);
                path.quadTo(-mw * 0.5f, wy - 0.07f * u, 0f, wy);
                path.quadTo(mw * 0.5f, wy + 0.07f * u, mw, wy);
                strokeLed(c, path, line, glow, core, 0.045f * u);
                break;
            }
            case "flat": {
                path.reset();
                path.moveTo(-mw * 0.85f, wy);
                path.lineTo(mw * 0.85f, wy);
                strokeLed(c, path, line, glow, withAlpha(led, 0.7f * alpha), 0.045f * u);
                break;
            }
            case "pout": {
                path.reset();
                path.addArc(-mw * 0.7f, wy - 0.02f * u, mw * 0.7f, wy + 0.12f * u, 200f, 140f);
                strokeLed(c, path, line, glow, core, 0.045f * u);
                break;
            }
            case "frown": {
                path.reset();
                path.addArc(-mw * 0.85f, wy - 0.03f * u, mw * 0.85f, wy + 0.13f * u, 200f, 140f);
                strokeLed(c, path, line, glow, core, 0.045f * u);
                break;
            }
            case "smirk": {
                path.reset();
                path.addArc(-mw * 0.55f, wy - 0.05f * u, mw * 0.85f, wy + 0.10f * u, 200f, 105f);
                strokeLed(c, path, line, glow, core, 0.045f * u);
                break;
            }
            case "tongue": {
                path.reset();
                path.addArc(-mw * 0.85f, wy - 0.10f * u, mw * 0.85f, wy + 0.04f * u, 20f, 140f);
                strokeLed(c, path, line, glow, core, 0.045f * u);
                fill.setColor(withAlpha(0xFFFF8FB4, 0.85f * alpha));
                c.drawOval(-mw * 0.28f, wy + 0.02f * u, mw * 0.28f, wy + 0.10f * u, fill);
                break;
            }
            case "munch": {
                float ch = 0.6f + 0.4f * (float) Math.abs(Math.sin(t * 4.0f));
                path.reset();
                path.addArc(-mw * 0.75f, wy - 0.11f * u * ch, mw * 0.75f, wy + 0.05f * u, 20f, 140f);
                strokeLed(c, path, line, glow, core, 0.045f * u);
                break;
            }
            case "smile": {
                path.reset();
                path.addArc(-mw, wy - 0.09f * u, mw, wy + 0.05f * u, 20f, 140f);
                strokeLed(c, path, line, glow, core, 0.045f * u);
                break;
            }
            default: { // cat — 잔물결 두 마루(기계 파형)
                path.reset();
                float w2 = mw * 0.52f;
                path.moveTo(-w2 * 2f, wy - 0.02f * u);
                path.quadTo(-w2, wy + 0.08f * u, 0f, wy - 0.01f * u);
                path.quadTo(w2, wy + 0.08f * u, w2 * 2f, wy - 0.02f * u);
                strokeLed(c, path, line, glow, core, 0.045f * u);
            }
        }
        c.restore();
    }

    // ------------------------------------------------------------ 집게 팔

    private static void drawArm(Canvas c, Paint fill, Paint line, Path path, PetState s,
                                float u, float t, float alpha,
                                int metal, int metalDark, int accent, int side) {
        String pose = s.tail == null ? "wag" : s.tail;
        float wag = clamp(s.tailWag, 0f, 1f);
        float swing = (float) Math.sin(t * (2.4f + 3.8f * wag) + (side > 0 ? 0.9f : 0f))
                * (0.10f + 0.30f * wag);
        float sx = side * 0.86f * u;
        float sy = -0.02f * u;
        float ex;
        float ey;
        float wx;
        float wy;
        switch (pose) {
            case "up":
                ex = side * 1.14f * u;
                ey = -0.46f * u + swing * 0.10f * u;
                wx = side * 1.08f * u;
                wy = -0.94f * u + swing * 0.20f * u;
                break;
            case "curl":
                ex = side * 1.06f * u;
                ey = 0.16f * u;
                wx = side * 0.52f * u;
                wy = 0.40f * u + swing * 0.10f * u;
                break;
            case "swish":
                if (side > 0) {
                    ex = 1.30f * u;
                    ey = 0.02f * u + swing * 0.18f * u;
                    wx = 1.62f * u + swing * 0.12f * u;
                    wy = -0.26f * u + swing * 0.42f * u;
                } else {
                    ex = -1.08f * u;
                    ey = 0.24f * u;
                    wx = -1.02f * u;
                    wy = 0.62f * u + swing * 0.18f * u;
                }
                break;
            case "droop":
                ex = side * 1.06f * u;
                ey = 0.34f * u;
                wx = side * 0.98f * u;
                wy = 0.88f * u + swing * 0.05f * u;
                break;
            case "tuck":
                ex = side * 1.00f * u;
                ey = 0.20f * u;
                wx = side * 0.96f * u;
                wy = 0.46f * u;
                break;
            default: // wag
                ex = side * (1.12f + 0.05f * wag) * u;
                ey = 0.22f * u + swing * 0.16f * u;
                wx = side * (1.24f + 0.08f * wag) * u;
                wy = 0.58f * u + swing * 0.30f * u;
                break;
        }

        // 팔 마디 (어두운 테두리 → 밝은 금속)
        line.setStyle(Paint.Style.STROKE);
        line.setStrokeCap(Paint.Cap.ROUND);
        line.setStrokeJoin(Paint.Join.ROUND);
        path.reset();
        path.moveTo(sx, sy);
        path.lineTo(ex, ey);
        path.lineTo(wx, wy);
        line.setStrokeWidth(0.15f * u);
        line.setColor(withAlpha(metalDark, alpha));
        c.drawPath(path, line);
        line.setStrokeWidth(0.075f * u);
        line.setColor(withAlpha(metal, alpha));
        c.drawPath(path, line);

        // 관절 캡
        fill.setColor(withAlpha(metalDark, alpha));
        c.drawCircle(sx, sy, 0.11f * u, fill);
        c.drawCircle(ex, ey, 0.075f * u, fill);
        fill.setColor(withAlpha(lighten(metal, 0.25f), 0.9f * alpha));
        c.drawCircle(sx, sy, 0.05f * u, fill);

        // 집게 손가락 2개
        float ang = (float) Math.atan2(wy - ey, wx - ex);
        float len = 0.20f * u;
        line.setStrokeWidth(0.055f * u);
        line.setColor(withAlpha(metalDark, alpha));
        c.drawLine(wx, wy,
                wx + (float) Math.cos(ang - 0.45f) * len,
                wy + (float) Math.sin(ang - 0.45f) * len, line);
        c.drawLine(wx, wy,
                wx + (float) Math.cos(ang + 0.45f) * len,
                wy + (float) Math.sin(ang + 0.45f) * len, line);
        // 손목 LED
        fill.setColor(withAlpha(accent, 0.30f * alpha));
        c.drawCircle(wx, wy, 0.10f * u, fill);
        fill.setColor(withAlpha(accent, 0.90f * alpha));
        c.drawCircle(wx, wy, 0.045f * u, fill);
    }

    // ------------------------------------------------------------ 헤드

    private static void drawHead(Canvas c, Paint fill, Paint line, Path path, PetState s,
                                 float u, float t, float alpha, float open,
                                 int metal, int metalDark, int accent, int led, int signal, int variant) {
        float hy = -1.42f * u;
        float esc = clamp(s.eyeSize, 0.78f, 1.28f);
        float halfW = 0.36f * u * esc;
        float halfH = 0.38f * u * esc;
        float gap = 0.42f * u * clamp(s.eyeGap, 0.80f, 1.30f);
        float lensR = 0.26f * u * esc;

        for (int side = -1; side <= 1; side += 2) {
            float hx = side * gap;

            // 그림자
            path.reset();
            path.addRoundRect(hx - halfW, hy - halfH + 0.05f * u, hx + halfW, hy + halfH + 0.05f * u,
                    0.15f * u, 0.15f * u, Path.Direction.CW);
            fill.setColor(withAlpha(metalDark, 0.5f * alpha));
            c.drawPath(path, fill);

            // 금속 하우징
            path.reset();
            path.addRoundRect(hx - halfW, hy - halfH, hx + halfW, hy + halfH,
                    0.15f * u, 0.15f * u, Path.Direction.CW);
            fill.setColor(withAlpha(metal, alpha));
            c.drawPath(path, fill);

            // 윗면 하이라이트
            path.reset();
            path.addRoundRect(hx - halfW * 0.84f, hy - halfH * 0.86f, hx + halfW * 0.84f, hy - halfH * 0.14f,
                    0.11f * u, 0.11f * u, Path.Direction.CW);
            fill.setColor(withAlpha(lighten(metal, 0.42f), 0.55f * alpha));
            c.drawPath(path, fill);

            // 테두리
            path.reset();
            path.addRoundRect(hx - halfW, hy - halfH, hx + halfW, hy + halfH,
                    0.15f * u, 0.15f * u, Path.Direction.CW);
            line.setStyle(Paint.Style.STROKE);
            line.setStrokeWidth(0.045f * u);
            line.setColor(withAlpha(metalDark, 0.85f * alpha));
            c.drawPath(path, line);

            // 렌즈 베젤 링
            fill.setColor(withAlpha(metalDark, alpha));
            c.drawCircle(hx, hy, lensR * 1.12f, fill);
            fill.setColor(withAlpha(LENS_GLASS, alpha));
            c.drawCircle(hx, hy, lensR * 1.02f, fill);
            fill.setColor(withAlpha(led, 0.28f * alpha));
            c.drawCircle(hx, hy, lensR * 0.94f, fill);

            // LED 눈동자 (렌즈 안으로 클립)
            c.save();
            path.reset();
            path.addCircle(hx, hy, lensR * 0.97f, Path.Direction.CW);
            c.clipPath(path);
            drawLedEye(c, fill, line, path, s, hx, hy, lensR, side < 0, open, t, alpha, led);
            c.restore();

            // 유리 반사
            path.reset();
            path.addArc(hx - lensR * 0.80f, hy - lensR * 0.86f,
                    hx + lensR * 0.22f, hy + lensR * 0.12f, 205f, 55f);
            line.setStyle(Paint.Style.STROKE);
            line.setStrokeWidth(0.05f * u);
            line.setColor(withAlpha(0xFFFFFFFF, 0.34f * alpha));
            c.drawPath(path, line);
        }

        // 옆 램프·김이·물방울 (볼터치 대신)
        drawSideLights(c, fill, line, path, s, u, alpha, hy, gap, halfW, halfH);

        // 안테나
        drawAntenna(c, fill, line, path, s, u, t, alpha, hy - halfH,
                metal, metalDark, accent, signal, variant);
    }

    private static void drawLedEye(Canvas c, Paint fill, Paint line, Path path, PetState s,
                                   float hx, float hy, float r, boolean left,
                                   float open, float t, float alpha, int led) {
        String eye = s.eye == null ? "round" : s.eye;
        boolean noSquash = eye.equals("closed") || eye.equals("happy_arc") || eye.equals("crescent")
                || eye.equals("squint") || eye.equals("cross");
        int core = withAlpha(blend(led, 0xFFFFFFFF, 0.30f), alpha);
        int glow = withAlpha(led, 0.45f * alpha);
        int dim = withAlpha(led, 0.60f * alpha);

        c.save();
        c.translate(hx, hy);
        if (!noSquash) c.scale(1f, open);
        line.setStyle(Paint.Style.STROKE);
        line.setStrokeCap(Paint.Cap.ROUND);
        line.setStrokeJoin(Paint.Join.ROUND);

        switch (eye) {
            case "happy_arc":
            case "crescent": {
                float w = eye.equals("crescent") ? 0.13f : 0.20f;
                path.reset();
                path.addArc(-r * 0.66f, -r * 0.30f, r * 0.66f, r * 0.64f, 200f, 140f);
                line.setStrokeWidth(r * w * 2.1f);
                line.setColor(glow);
                c.drawPath(path, line);
                line.setStrokeWidth(r * w);
                line.setColor(core);
                c.drawPath(path, line);
                break;
            }
            case "closed": {
                line.setStrokeWidth(r * 0.11f);
                line.setColor(glow);
                c.drawLine(-r * 0.52f, 0f, r * 0.52f, 0f, line);
                line.setStrokeWidth(r * 0.06f);
                line.setColor(dim);
                c.drawLine(-r * 0.52f, 0f, r * 0.52f, 0f, line);
                break;
            }
            case "wink": {
                if (left) {
                    fill.setColor(glow);
                    c.drawCircle(0f, 0f, r * 0.66f, fill);
                    fill.setColor(core);
                    c.drawCircle(0f, 0f, r * 0.46f, fill);
                    fill.setColor(withAlpha(0xFFFFFFFF, 0.85f * alpha));
                    c.drawCircle(-r * 0.14f, -r * 0.16f, r * 0.13f, fill);
                } else {
                    path.reset();
                    path.addArc(-r * 0.66f, -r * 0.30f, r * 0.66f, r * 0.52f, 200f, 140f);
                    line.setStrokeWidth(r * 0.16f);
                    line.setColor(core);
                    c.drawPath(path, line);
                }
                break;
            }
            case "wide": {
                fill.setColor(withAlpha(0xFFFFFFFF, 0.95f * alpha));
                c.drawCircle(0f, 0f, r * 0.62f, fill);
                fill.setColor(withAlpha(0xFF0B0D11, alpha));
                c.drawCircle(0f, r * 0.05f, r * 0.36f, fill);
                fill.setColor(withAlpha(0xFFFFFFFF, 0.9f * alpha));
                c.drawCircle(-r * 0.14f, -r * 0.14f, r * 0.12f, fill);
                break;
            }
            case "half": {
                // 셔터 반쯤 내려온 모양
                fill.setColor(glow);
                c.drawArc(-r * 0.68f, -r * 0.68f, r * 0.68f, r * 0.68f, 0f, 180f, true, fill);
                fill.setColor(withAlpha(led, 0.85f * alpha));
                c.drawArc(-r * 0.68f, -r * 0.68f, r * 0.68f, r * 0.68f, 0f, 180f, true, fill);
                line.setStrokeWidth(r * 0.09f);
                line.setColor(core);
                c.drawLine(-r * 0.68f, 0f, r * 0.68f, 0f, line);
                break;
            }
            case "squint": {
                fill.setColor(glow);
                c.drawOval(-r * 0.64f, -r * 0.20f, r * 0.64f, r * 0.20f, fill);
                fill.setColor(core);
                c.drawOval(-r * 0.58f, -r * 0.10f, r * 0.58f, r * 0.10f, fill);
                break;
            }
            case "cross": {
                float dir = left ? 1f : -1f;
                path.reset();
                path.moveTo(-dir * r * 0.42f, -r * 0.42f);
                path.lineTo(dir * r * 0.30f, 0f);
                path.lineTo(-dir * r * 0.42f, r * 0.42f);
                line.setStrokeWidth(r * 0.19f);
                line.setColor(glow);
                c.drawPath(path, line);
                line.setStrokeWidth(r * 0.11f);
                line.setColor(core);
                c.drawPath(path, line);
                break;
            }
            case "spiral": {
                line.setStrokeWidth(r * 0.075f);
                for (int i = 1; i <= 2; i++) {
                    line.setColor(i == 1 ? core : dim);
                    c.drawCircle(0f, 0f, r * 0.20f * i, line);
                }
                line.setColor(core);
                c.drawLine(0f, 0f, r * 0.50f, 0f, line);
                break;
            }
            case "star": {
                fill.setColor(withAlpha(led, 0.22f * alpha));
                c.drawCircle(0f, 0f, r * 0.66f, fill);
                fill.setColor(core);
                star(path, 0f, 0f, r * 0.62f, r * 0.27f, 5);
                c.drawPath(path, fill);
                break;
            }
            case "heart": {
                fill.setColor(withAlpha(led, 0.22f * alpha));
                c.drawCircle(0f, 0f, r * 0.66f, fill);
                fill.setColor(core);
                heart(path, 0f, -r * 0.04f, r * 0.52f);
                c.drawPath(path, fill);
                fill.setColor(withAlpha(0xFFFFFFFF, 0.55f * alpha));
                c.drawCircle(-r * 0.16f, -r * 0.20f, r * 0.08f, fill);
                break;
            }
            case "tear": {
                fill.setColor(glow);
                c.drawCircle(0f, -r * 0.10f, r * 0.62f, fill);
                fill.setColor(core);
                c.drawCircle(0f, -r * 0.10f, r * 0.44f, fill);
                fill.setColor(withAlpha(0xFFFFFFFF, 0.85f * alpha));
                c.drawCircle(-r * 0.14f, -r * 0.24f, r * 0.12f, fill);
                fill.setColor(withAlpha(0xFF8FD8FF, 0.9f * alpha));
                drop(path, 0f, r * 0.5f, r * 0.16f);
                c.drawPath(path, fill);
                break;
            }
            case "dot": {
                fill.setColor(glow);
                c.drawCircle(0f, 0f, r * 0.34f, fill);
                fill.setColor(core);
                c.drawCircle(0f, 0f, r * 0.20f, fill);
                break;
            }
            case "sparkle": {
                fill.setColor(glow);
                c.drawCircle(0f, 0f, r * 0.54f, fill);
                fill.setColor(core);
                c.drawCircle(0f, 0f, r * 0.38f, fill);
                fill.setColor(withAlpha(0xFFFFFFFF, 0.9f * alpha));
                star(path, r * 0.22f, -r * 0.22f, r * 0.24f, r * 0.09f, 4);
                c.drawPath(path, fill);
                break;
            }
            default: { // round
                fill.setColor(withAlpha(led, 0.30f * alpha));
                c.drawCircle(0f, 0f, r * 0.70f, fill);
                fill.setColor(core);
                c.drawCircle(0f, 0f, r * 0.46f, fill);
                fill.setColor(withAlpha(0xFFFFFFFF, 0.90f * alpha));
                c.drawCircle(-r * 0.15f, -r * 0.17f, r * 0.14f, fill);
            }
        }
        c.restore();
    }

    private static void drawSideLights(Canvas c, Paint fill, Paint line, Path path, PetState s,
                                       float u, float alpha, float hy,
                                       float gap, float halfW, float halfH) {
        String cheek = s.cheek == null ? "none" : s.cheek;
        float lx = -(gap + halfW * 0.96f);
        float rx = gap + halfW * 0.96f;
        switch (cheek) {
            case "blush": {
                fill.setColor(withAlpha(0xFFFF7FA8, 0.32f * alpha));
                c.drawOval(lx - 0.09f * u, hy + 0.04f * u, lx + 0.09f * u, hy + 0.22f * u, fill);
                c.drawOval(rx - 0.09f * u, hy + 0.04f * u, rx + 0.09f * u, hy + 0.22f * u, fill);
                break;
            }
            case "sweat": {
                fill.setColor(withAlpha(0xFF8FD8FF, 0.9f * alpha));
                drop(path, rx + 0.10f * u, hy - 0.06f * u, 0.10f * u);
                c.drawPath(path, fill);
                break;
            }
            case "anger": {
                line.setStyle(Paint.Style.STROKE);
                line.setStrokeWidth(0.05f * u);
                line.setColor(withAlpha(0xFFFF5A48, 0.9f * alpha));
                for (int k = 0; k < 3; k++) {
                    float by = hy - halfH - 0.02f * u - k * 0.07f * u;
                    c.drawLine(rx - 0.08f * u, by, rx + 0.10f * u, by - 0.09f * u, line);
                }
                fill.setColor(withAlpha(0xFFFF5A48, 0.85f * alpha));
                c.drawCircle(rx, hy + 0.12f * u, 0.05f * u, fill);
                break;
            }
            case "shadow": {
                fill.setColor(withAlpha(0xFF11141A, 0.32f * alpha));
                c.drawOval(-gap - halfW * 0.82f, hy - halfH * 0.92f,
                        -gap + halfW * 0.82f, hy + halfH * 0.06f, fill);
                c.drawOval(gap - halfW * 0.82f, hy - halfH * 0.92f,
                        gap + halfW * 0.82f, hy + halfH * 0.06f, fill);
                break;
            }
            case "tear": {
                fill.setColor(withAlpha(0xFF8FD8FF, 0.9f * alpha));
                drop(path, lx, hy + halfH * 0.78f, 0.11f * u);
                c.drawPath(path, fill);
                break;
            }
            default:
        }
    }

    private static void drawAntenna(Canvas c, Paint fill, Paint line, Path path, PetState s,
                                    float u, float t, float alpha, float headTop,
                                    int metal, int metalDark, int accent, int signal, int variant) {
        String pose = s.ear == null ? "perk" : s.ear;
        float base = clamp(s.earAngle, 0f, 60f);
        float wig = (float) Math.sin(t * 7.0f + 0.4f);
        float deg;
        switch (pose) {
            case "soft":
                deg = base * 0.55f + 8f;
                break;
            case "twitch":
                deg = base * 0.30f + wig * 9f;
                break;
            case "droop":
                deg = 44f + base * 0.35f;
                break;
            case "flat":
                deg = 66f + base * 0.20f;
                break;
            default: // perk
                deg = base * 0.22f;
                break;
        }

        float bx = 0.22f * u;
        float by = headTop + 0.04f * u;

        c.save();
        c.rotate(deg * (variant == 1 ? 0.35f : 0.9f), bx, by);
        line.setStyle(Paint.Style.STROKE);
        line.setStrokeCap(Paint.Cap.ROUND);
        line.setStrokeJoin(Paint.Join.ROUND);

        if (variant == 1) {
            // 더듬이 2개
            for (int side = -1; side <= 1; side += 2) {
                c.save();
                c.rotate(side * (16f + Math.abs(wig) * 4f), bx, by);
                line.setStrokeWidth(0.05f * u);
                line.setColor(withAlpha(metalDark, alpha));
                c.drawLine(bx, by, bx + side * 0.05f * u, by - 0.42f * u, line);
                fill.setColor(withAlpha(signal, 0.25f * alpha));
                c.drawCircle(bx + side * 0.05f * u, by - 0.42f * u, 0.10f * u, fill);
                fill.setColor(withAlpha(signal, 0.95f * alpha));
                c.drawCircle(bx + side * 0.05f * u, by - 0.42f * u, 0.05f * u, fill);
                c.restore();
            }
        } else if (variant == 2) {
            // 작은 접시
            line.setStrokeWidth(0.055f * u);
            line.setColor(withAlpha(metalDark, alpha));
            c.drawLine(bx, by, bx, by - 0.20f * u, line);
            line.setStrokeWidth(0.05f * u);
            line.setColor(withAlpha(metal, alpha));
            path.reset();
            path.addArc(bx - 0.17f * u, by - 0.36f * u, bx + 0.17f * u, by - 0.18f * u, 190f, 160f);
            c.drawPath(path, line);
            fill.setColor(withAlpha(signal, 0.28f * alpha));
            c.drawCircle(bx, by - 0.30f * u, 0.12f * u, fill);
            fill.setColor(withAlpha(signal, 0.95f * alpha));
            c.drawCircle(bx, by - 0.30f * u, 0.05f * u, fill);
        } else if (variant == 3) {
            // 볼 안테나
            line.setStrokeWidth(0.06f * u);
            line.setColor(withAlpha(metalDark, alpha));
            c.drawLine(bx, by, bx, by - 0.18f * u, line);
            fill.setColor(withAlpha(metal, alpha));
            c.drawCircle(bx, by - 0.27f * u, 0.11f * u, fill);
            fill.setColor(withAlpha(signal, 0.25f * alpha));
            c.drawCircle(bx, by - 0.27f * u, 0.18f * u, fill);
            fill.setColor(withAlpha(signal, 0.95f * alpha));
            c.drawCircle(bx, by - 0.27f * u, 0.06f * u, fill);
        } else {
            // 곧은 채찍 안테나
            line.setStrokeWidth(0.055f * u);
            line.setColor(withAlpha(metalDark, alpha));
            c.drawLine(bx, by, bx, by - 0.50f * u, line);
            fill.setColor(withAlpha(signal, 0.25f * alpha));
            c.drawCircle(bx, by - 0.55f * u, 0.13f * u, fill);
            fill.setColor(withAlpha(signal, 0.95f * alpha));
            c.drawCircle(bx, by - 0.55f * u, 0.065f * u, fill);
        }
        c.restore();

        // 신호 파형 (감정이 세면 퍼져 나간다)
        float eager = clamp(Math.max(s.spin, s.effectCount >= 4 ? 0.55f : 0f), 0f, 1f);
        if (eager > 0.05f) {
            float tipY = headTop - 0.50f * u;
            line.setStyle(Paint.Style.STROKE);
            for (int i = 0; i < 2; i++) {
                float phase = ((t * 0.9f) + i * 0.5f) % 1f;
                line.setStrokeWidth(0.04f * u);
                line.setColor(withAlpha(signal, (1f - phase) * 0.35f * eager * alpha));
                float rr = (0.12f + 0.30f * phase) * u;
                path.reset();
                path.addArc(bx - rr, tipY - rr * 0.7f, bx + rr, tipY + rr * 0.7f, 200f, 140f);
                c.drawPath(path, line);
            }
        }
    }

    // ------------------------------------------------------------ LED 색

    /** 렌즈 LED 색 — 표정마다 다른 빛. */
    private static int eyeLed(PetState s, int accent) {
        String eye = s.eye == null ? "round" : s.eye;
        switch (eye) {
            case "heart":
                return 0xFFFF6FA8;
            case "star":
                return 0xFFFFD24A;
            case "cross":
                return 0xFFFF5A48;
            case "spiral":
                return 0xFF8FE6FF;
            case "tear":
                return 0xFF7FD4FF;
            case "wide":
                return 0xFFF4F8FF;
            default:
                return blend(accent, 0xFFFFF6D8, 0.45f);
        }
    }

    /** 안테나 끝 램프 색 — 감정에 맞는 신호. */
    private static int signalColor(PetState s, int accent) {
        String e = s.emotion == null ? "" : s.emotion;
        switch (e) {
            case "경계":
            case "놀람":
            case "삐짐":
            case "억울함":
            case "질투":
            case "투덜거림":
                return 0xFFFF5A48;
            case "졸림":
            case "나른함":
            case "멍때림":
            case "평온":
                return 0xFF6FA8FF;
            case "사랑":
            case "감동":
            case "고마움":
            case "설렘":
                return 0xFFFF7FB0;
            case "배고픔":
                return 0xFFFFB347;
            case "집중":
                return 0xFF7FFFB0;
            default:
                return blend(accent, 0xFFFFFFFF, 0.25f);
        }
    }

    /** 10마리 고유 색에서 안테나 형태를 뽑는다(채찍/더듬이/접시/볼). */
    private static int antennaVariant(int petColor, int petAccent) {
        int h = (petColor * 31 + petAccent * 17) ^ (petColor >>> 9);
        return Math.abs(h) % 4;
    }

    private static void strokeLed(Canvas c, Path path, Paint line, int glow, int core, float w) {
        line.setStyle(Paint.Style.STROKE);
        line.setStrokeCap(Paint.Cap.ROUND);
        line.setStrokeJoin(Paint.Join.ROUND);
        line.setStrokeWidth(w * 2.6f);
        line.setColor(glow);
        c.drawPath(path, line);
        line.setStrokeWidth(w);
        line.setColor(core);
        c.drawPath(path, line);
    }

    // ------------------------------------------------------------ 이펙트

    /** 감정 이펙트(하트·별·물음표·zzz…)를 머리 둘레에 띄운다. */
    public static void drawEffects(Canvas c, Paint fill, Paint line, Paint text, Path path,
                                   PetState s, float cx, float cy, float u, float t, float alpha) {
        String effect = s.effect == null ? "none" : s.effect;
        int n = Math.min(8, s.effectCount);
        if (effect.equals("none") || n <= 0) return;
        for (int i = 0; i < n; i++) {
            float phase = ((t * 0.22f) + i * (1f / n)) % 1f;
            float angle = (float) (i * 2.399 + (s.spin > 0.3f ? t * 1.6f : 0));
            float orbit = u * (1.28f + 0.18f * (i % 3));
            float ex = cx + (float) Math.cos(angle) * orbit;
            float ey = cy - u * 1.05f + (float) Math.sin(angle) * orbit * 0.45f
                    + PetMath.rise(phase) * u * 1.15f;
            float a = PetMath.fadeInOut(phase) * alpha;
            float size = (0.75f + 0.25f * (float) Math.sin(t * 2.6f + i)) * u * 0.24f;
            drawEffect(c, fill, line, text, path, effect, ex, ey, size, a, t + i, angle);
        }
    }

    private static void drawEffect(Canvas c, Paint fill, Paint line, Paint text, Path path,
                                   String effect, float x, float y, float s,
                                   float alpha, float t, float angle) {
        switch (effect) {
            case "heart":
                fill.setColor(withAlpha(0xFFFF6F91, alpha));
                heart(path, x, y, s);
                c.drawPath(path, fill);
                return;
            case "note":
                fill.setColor(withAlpha(0xFF5B6EE1, alpha));
                c.drawCircle(x - s * 0.25f, y + s * 0.35f, s * 0.42f, fill);
                line.setColor(withAlpha(0xFF5B6EE1, alpha));
                line.setStrokeWidth(Math.max(1.2f, s * 0.18f));
                c.drawLine(x + s * 0.12f, y + s * 0.3f, x + s * 0.12f, y - s * 0.9f, line);
                c.drawLine(x + s * 0.12f, y - s * 0.9f, x + s * 0.75f, y - s * 0.65f, line);
                return;
            case "question":
                text.setColor(withAlpha(0xFF8A63D2, alpha));
                text.setTextSize(s * 2.3f);
                text.setTextAlign(Paint.Align.CENTER);
                c.drawText("?", x, y, text);
                return;
            case "exclaim":
                text.setColor(withAlpha(0xFFE4565A, alpha));
                text.setTextSize(s * 2.4f);
                text.setTextAlign(Paint.Align.CENTER);
                c.drawText("!", x, y, text);
                return;
            case "dots":
                text.setColor(withAlpha(0xFF8C93A8, alpha));
                text.setTextSize(s * 2.2f);
                text.setTextAlign(Paint.Align.CENTER);
                c.drawText("…", x, y, text);
                return;
            case "bolt":
                fill.setColor(withAlpha(0xFFFFC93C, alpha));
                path.reset();
                path.moveTo(x, y - s);
                path.lineTo(x + s * 0.7f, y - s * 0.1f);
                path.lineTo(x + s * 0.15f, y - s * 0.1f);
                path.lineTo(x + s * 0.5f, y + s);
                path.lineTo(x - s * 0.65f, y - s * 0.35f);
                path.lineTo(x - s * 0.05f, y - s * 0.35f);
                path.close();
                c.drawPath(path, fill);
                return;
            case "zzz":
                text.setColor(withAlpha(0xFF6B6B95, alpha));
                text.setTextAlign(Paint.Align.CENTER);
                text.setTextSize(s * (1.4f + 0.5f * (t % 1f)));
                c.drawText("z", x, y, text);
                return;
            case "sparkle":
                line.setColor(withAlpha(0xFFFFF3A6, alpha));
                line.setStrokeWidth(Math.max(1.0f, s * 0.22f));
                c.drawLine(x - s * 0.8f, y, x + s * 0.8f, y, line);
                c.drawLine(x, y - s * 0.8f, x, y + s * 0.8f, line);
                c.drawLine(x - s * 0.4f, y - s * 0.4f, x + s * 0.4f, y + s * 0.4f, line);
                c.drawLine(x - s * 0.4f, y + s * 0.4f, x + s * 0.4f, y - s * 0.4f, line);
                return;
            case "star":
                fill.setColor(withAlpha(0xFFFFD34D, alpha));
                c.save();
                c.rotate((float) Math.toDegrees(angle) + t * 40f, x, y);
                star(path, x, y, s * 1.1f, s * 0.45f, 5);
                c.drawPath(path, fill);
                c.restore();
                return;
            case "drop":
                fill.setColor(withAlpha(0xFF8FD8FF, alpha));
                drop(path, x, y, s * 0.9f);
                c.drawPath(path, fill);
                return;
            case "anger":
                line.setColor(withAlpha(0xFFE4565A, alpha));
                line.setStrokeWidth(Math.max(1.2f, s * 0.24f));
                for (int k = 0; k < 4; k++) {
                    double a = Math.PI / 2 * k + Math.PI / 4;
                    c.drawLine(x + (float) Math.cos(a) * s * 0.35f, y + (float) Math.sin(a) * s * 0.35f,
                            x + (float) Math.cos(a) * s, y + (float) Math.sin(a) * s, line);
                }
                return;
            case "cloud":
                fill.setColor(withAlpha(0xFFB7C2D6, alpha));
                c.drawCircle(x - s * 0.6f, y, s * 0.6f, fill);
                c.drawCircle(x, y - s * 0.3f, s * 0.75f, fill);
                c.drawCircle(x + s * 0.6f, y, s * 0.6f, fill);
                c.drawRect(x - s * 0.6f, y, x + s * 0.6f, y + s * 0.55f, fill);
                return;
            case "food":
                fill.setColor(withAlpha(0xFFC98A50, alpha));
                c.drawOval(x - s * 0.75f, y - s * 0.5f, x + s * 0.35f, y + s * 0.55f, fill);
                line.setColor(withAlpha(0xFFF6E7D2, alpha));
                line.setStrokeWidth(Math.max(1.0f, s * 0.28f));
                c.drawLine(x + s * 0.2f, y + s * 0.25f, x + s * 0.95f, y + s * 0.85f, line);
                c.drawCircle(x + s * 1.0f, y + s * 0.9f, s * 0.2f, fill);
                return;
            case "steam":
                line.setColor(withAlpha(0xFFA9B0C4, alpha));
                line.setStrokeWidth(Math.max(1.0f, s * 0.20f));
                for (int k = -1; k <= 1; k++) {
                    path.reset();
                    path.moveTo(x + k * s * 0.45f, y + s * 0.6f);
                    path.cubicTo(x + k * s * 0.45f - s * 0.35f, y + s * 0.1f,
                            x + k * s * 0.45f + s * 0.35f, y - s * 0.2f,
                            x + k * s * 0.45f, y - s * 0.7f);
                    c.drawPath(path, line);
                }
                return;
            default:
        }
    }

    // ------------------------------------------------------------ 도형·색 헬퍼

    private static void heart(Path p, float x, float y, float s) {
        p.reset();
        p.moveTo(x, y + s * 0.85f);
        p.cubicTo(x - s * 1.25f, y - s * 0.15f, x - s * 0.55f, y - s * 1.0f, x, y - s * 0.35f);
        p.cubicTo(x + s * 0.55f, y - s * 1.0f, x + s * 1.25f, y - s * 0.15f, x, y + s * 0.85f);
        p.close();
    }

    private static void star(Path p, float x, float y, float outer, float inner, int points) {
        p.reset();
        for (int i = 0; i < points * 2; i++) {
            double a = -Math.PI / 2 + i * Math.PI / points;
            float r = (i % 2 == 0) ? outer : inner;
            float px = x + (float) Math.cos(a) * r;
            float py = y + (float) Math.sin(a) * r;
            if (i == 0) p.moveTo(px, py);
            else p.lineTo(px, py);
        }
        p.close();
    }

    private static void drop(Path p, float x, float y, float s) {
        p.reset();
        p.moveTo(x, y - s * 1.3f);
        p.cubicTo(x + s * 1.0f, y - s * 0.2f, x + s * 0.75f, y + s * 0.8f, x, y + s * 0.8f);
        p.cubicTo(x - s * 0.75f, y + s * 0.8f, x - s * 1.0f, y - s * 0.2f, x, y - s * 1.3f);
        p.close();
    }

    public static int rgb(int[] c, int fallback) {
        if (c == null || c.length < 3) return fallback;
        return 0xFF000000 | (clamp8(c[0]) << 16) | (clamp8(c[1]) << 8) | clamp8(c[2]);
    }

    private static int clamp8(int v) {
        return v < 0 ? 0 : (v > 255 ? 255 : v);
    }

    public static int withAlpha(int color, float a) {
        int al = Math.round(Math.max(0f, Math.min(1f, a)) * 255f);
        return (color & 0x00FFFFFF) | (al << 24);
    }

    public static int blend(int a, int b, float k) {
        float t = Math.max(0f, Math.min(1f, k));
        int ar = (a >> 16) & 0xFF, ag = (a >> 8) & 0xFF, ab = a & 0xFF;
        int br = (b >> 16) & 0xFF, bg = (b >> 8) & 0xFF, bb = b & 0xFF;
        int r = Math.round(ar + (br - ar) * t);
        int g = Math.round(ag + (bg - ag) * t);
        int bl = Math.round(ab + (bb - ab) * t);
        return 0xFF000000 | (r << 16) | (g << 8) | bl;
    }

    public static int lighten(int color, float t) {
        return blend(color, 0xFFFFFFFF, t);
    }

    public static int darken(int color, float t) {
        return blend(color, 0xFF2A2030, t);
    }

    private static float clamp(float v, float lo, float hi) {
        return v < lo ? lo : (v > hi ? hi : v);
    }
}
