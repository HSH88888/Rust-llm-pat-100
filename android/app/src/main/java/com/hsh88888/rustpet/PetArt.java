package com.hsh88888.rustpet;

import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.RectF;

/**
 * 귀여운 2D 동물 펫 한 마리를 그린다.
 *
 * 둥글고 폭신한 머리 + 통통한 몸통, 안쪽이 분홍인 쫑긋한 귀, 살랑이는 폭신한 꼬리,
 * 작은 앞발 2개, 큰 반짝이는 눈(흰 하이라이트 2개), 작은 삼각 코, ω 고양이 입.
 * 러스트가 내려준 상태(눈·입·볼·이펙트·귀/꼬리 모양과 각도·앞발·바운스)를 그대로 반영한다.
 *
 * 3D 월드(작게, 여러 마리)와 집중 보기(크게) 모두 이 한 함수로 그린다.
 */
public final class PetArt {
    private PetArt() {
    }

    private static final int INK = 0xFF3A2E3C;
    private static final int NOSE = 0xFFE98AA6;
    private static final int INNER_EAR = 0xFFFFB3C8;
    private static final int TONGUE = 0xFFF58FA0;
    private static final int BLUSH = 0x66FF7FA0;

    /** 펫 한 마리를 (cx, cy) 중심에 u 단위로 그린다. */
    public static void draw(Canvas c, Paint fill, Paint line, Paint text, Path path,
                            PetState s, int petColor, int petAccent,
                            float cx, float cy, float u, float alpha, float t) {
        if (s == null || u <= 0f || alpha <= 0.01f) return;
        int color = blend(petColor, rgb(s.color, 0xFFFFC440), 0.58f);
        int accent = blend(petAccent, rgb(s.accent, 0xFFFFEC96), 0.50f);
        int bodyDark = darken(color, 0.18f);
        float bob = 0f;

        c.save();
        c.translate(cx, cy);
        if (s.tilt != 0f) c.rotate(s.tilt * 0.6f);

        // ---- 그림자 (발밑) ----
        fill.setColor(withAlpha(0xFF3A2E3C, 0.10f * alpha));
        c.drawOval(-1.02f * u, 1.46f * u, 1.02f * u, 1.80f * u, fill);

        // ---- 꼬리 (몸 뒤) ----
        drawTail(c, fill, line, path, s, bodyDark, accent, u, t, alpha);

        // ---- 몸통 (포동포동한 물방울) ----
        path.reset();
        path.moveTo(0f, -0.16f * u);
        path.cubicTo(1.10f * u, 0.02f * u, 1.20f * u, 1.30f * u, 0f, 1.62f * u);
        path.cubicTo(-1.20f * u, 1.30f * u, -1.10f * u, 0.02f * u, 0f, -0.16f * u);
        path.close();
        fill.setColor(withAlpha(color, alpha));
        c.drawPath(path, fill);

        // 배 부분 살짝 밝게
        fill.setColor(withAlpha(lighten(accent, 0.35f), 0.38f * alpha));
        c.drawOval(-0.50f * u, 0.60f * u, 0.50f * u, 1.32f * u, fill);

        // ---- 앞발 2개 (신나면 까딱까딱) ----
        float pawLift = (float) Math.sin(t * 7.0 + 0.4) * s.paw * 0.24f * u;
        fill.setColor(withAlpha(lighten(color, 0.32f), alpha));
        c.drawOval(-0.86f * u, 1.26f * u - pawLift, -0.22f * u, 1.58f * u - pawLift, fill);
        c.drawOval(0.22f * u, 1.26f * u + pawLift, 0.86f * u, 1.58f * u + pawLift, fill);
        // 발가락 2줄
        line.setStyle(Paint.Style.STROKE);
        line.setStrokeWidth(0.040f * u);
        line.setColor(withAlpha(bodyDark, 0.45f * alpha));
        c.drawLine(-0.66f * u, 1.34f * u - pawLift, -0.64f * u, 1.48f * u - pawLift, line);
        c.drawLine(-0.42f * u, 1.34f * u - pawLift, -0.44f * u, 1.48f * u - pawLift, line);
        c.drawLine(0.66f * u, 1.34f * u + pawLift, 0.64f * u, 1.48f * u + pawLift, line);
        c.drawLine(0.42f * u, 1.34f * u + pawLift, 0.44f * u, 1.48f * u + pawLift, line);

        // ---- 머리 (둥글고 폭신) ----
        float headY = -1.08f * u;
        float headR = 1.22f * u;
        fill.setColor(withAlpha(color, alpha));
        c.drawCircle(0f, headY, headR, fill);

        // ---- 귀 ----
        drawEar(c, fill, line, path, s, color, u, t, -1f, alpha);
        drawEar(c, fill, line, path, s, color, u, t, 1f, alpha);

        // ---- 얼굴 ----
        drawFace(c, fill, line, path, s, u, headY, alpha, t);

        c.restore();
    }

    // ------------------------------------------------------------ 꼬리

    private static void drawTail(Canvas c, Paint fill, Paint line, Path path, PetState s,
                                 int body, int accent, float u, float t, float alpha) {
        String pose = s.tail == null ? "wag" : s.tail;
        float wag = Math.max(0f, Math.min(1f, s.tailWag));
        float swing = (float) Math.sin(t * (3.0 + 4.0 * wag)) * (0.12f + 0.42f * wag) * u;

        float bx = 0.58f * u;
        float by = 1.24f * u;
        float c1x;
        float c1y;
        float c2x;
        float c2y;
        float tx;
        float ty;
        switch (pose) {
            case "up":
                c1x = 1.42f * u;
                c1y = 0.95f * u;
                c2x = 1.45f * u;
                c2y = -0.15f * u;
                tx = 1.16f * u + swing * 0.5f;
                ty = -0.98f * u;
                break;
            case "curl":
                c1x = 1.70f * u;
                c1y = 1.45f * u;
                c2x = 1.16f * u;
                c2y = 1.98f * u;
                tx = 0.62f * u + swing * 0.4f;
                ty = 1.72f * u;
                break;
            case "swish":
                c1x = 1.52f * u + swing;
                c1y = 0.72f * u;
                c2x = 1.62f * u + swing * 1.3f;
                c2y = -0.05f * u;
                tx = 1.30f * u + swing * 1.5f;
                ty = -0.78f * u;
                break;
            case "droop":
                c1x = 1.24f * u;
                c1y = 1.68f * u;
                c2x = 1.02f * u;
                c2y = 2.08f * u;
                tx = 0.78f * u + swing * 0.3f;
                ty = 2.22f * u;
                break;
            case "tuck":
                c1x = 0.92f * u;
                c1y = 1.50f * u;
                c2x = 0.98f * u;
                c2y = 1.68f * u;
                tx = 0.74f * u + swing * 0.2f;
                ty = 1.78f * u;
                break;
            default: // wag
                c1x = 1.50f * u + swing;
                c1y = 0.72f * u;
                c2x = 1.58f * u + swing * 1.3f;
                c2y = -0.10f * u;
                tx = 1.24f * u + swing * 1.5f;
                ty = -0.86f * u;
                break;
        }

        // 척추를 따라가며 두께가 변하는 폭신한 꼬리 (겹친 원 = 복실복실)
        int n = 12;
        float[] px = new float[n + 1];
        float[] py = new float[n + 1];
        for (int i = 0; i <= n; i++) {
            float k = i / (float) n;
            float mk = 1f - k;
            px[i] = mk * mk * mk * bx + 3f * mk * mk * k * c1x + 3f * mk * k * k * c2x + k * k * k * tx;
            py[i] = mk * mk * mk * by + 3f * mk * mk * k * c1y + 3f * mk * k * k * c2y + k * k * k * ty;
        }
        fill.setColor(withAlpha(body, alpha));
        for (int i = 0; i <= n; i++) {
            float k = i / (float) n;
            float w = (0.40f - 0.20f * k + 0.08f * (float) Math.sin(Math.PI * k)) * u;
            c.drawCircle(px[i], py[i], w, fill);
        }
        // 꼬리 끝 폭신한 밝은 부분
        fill.setColor(withAlpha(lighten(body, 0.28f), 0.95f * alpha));
        c.drawCircle(tx, ty, 0.26f * u, fill);
        fill.setColor(withAlpha(lighten(body, 0.60f), 0.45f * alpha));
        c.drawCircle(tx - 0.06f * u, ty - 0.07f * u, 0.09f * u, fill);
    }

    // ------------------------------------------------------------ 귀

    private static void drawEar(Canvas c, Paint fill, Paint line, Path path, PetState s,
                                int color, float u, float t, float sign, float alpha) {
        String pose = s.ear == null ? "perk" : s.ear;
        float base = Math.max(0f, Math.min(60f, s.earAngle));
        float deg;
        switch (pose) {
            case "soft":
                deg = sign * (base * 0.55f + 10f);
                break;
            case "twitch":
                deg = sign * (base * 0.35f + (float) Math.sin(t * 7.5 + (sign > 0 ? 0.9 : 0)) * 7f);
                break;
            case "droop":
                deg = sign * (48f + base * 0.35f);
                break;
            case "flat":
                deg = sign * (74f + base * 0.2f);
                break;
            default: // perk
                deg = sign * (base * 0.28f);
                break;
        }
        c.save();
        c.rotate(deg, sign * 0.82f * u, -1.92f * u);
        path.reset();
        path.moveTo(sign * 0.30f * u, -1.95f * u);
        path.quadTo(sign * 0.52f * u, -2.85f * u, sign * 0.86f * u, -3.02f * u);
        path.quadTo(sign * 1.22f * u, -2.55f * u, sign * 1.08f * u, -1.78f * u);
        path.quadTo(sign * 0.70f * u, -1.65f * u, sign * 0.30f * u, -1.95f * u);
        path.close();
        fill.setColor(withAlpha(color, alpha));
        c.drawPath(path, fill);
        // 안쪽 분홍
        path.reset();
        path.moveTo(sign * 0.52f * u, -1.94f * u);
        path.quadTo(sign * 0.66f * u, -2.60f * u, sign * 0.84f * u, -2.74f * u);
        path.quadTo(sign * 1.02f * u, -2.45f * u, sign * 0.94f * u, -1.92f * u);
        path.quadTo(sign * 0.72f * u, -1.85f * u, sign * 0.52f * u, -1.94f * u);
        path.close();
        fill.setColor(withAlpha(INNER_EAR, 0.85f * alpha));
        c.drawPath(path, fill);
        c.restore();
    }

    // ------------------------------------------------------------ 얼굴

    private static void drawFace(Canvas c, Paint fill, Paint line, Path path, PetState s,
                                 float u, float headY, float alpha, float t) {
        float eyeR = 0.30f * u * Math.max(0.5f, Math.min(1.9f, s.eyeSize));
        float gap = 0.56f * u * Math.max(0.8f, Math.min(1.3f, s.eyeGap));
        float eyeY = headY - 0.18f * u;
        float blink = PetMath.blinkOpenness(t, Math.max(0.05f, s.blinkRate));
        float open = Math.max(0.10f, blink);

        drawEye(c, fill, line, path, -gap, eyeY, eyeR, s.eye, true, open, alpha);
        drawEye(c, fill, line, path, gap, eyeY, eyeR, s.eye, false, open, alpha);

        drawCheeks(c, fill, line, path, s, u, headY, alpha);

        // 코 (작은 삼각형)
        float noseW = 0.20f * u;
        float noseH = 0.15f * u;
        float noseY = headY + 0.30f * u;
        path.reset();
        path.moveTo(-noseW, noseY);
        path.quadTo(0f, noseY + noseH * 1.7f, noseW, noseY);
        path.quadTo(0f, noseY - noseH * 0.55f, -noseW, noseY);
        path.close();
        fill.setColor(withAlpha(NOSE, alpha));
        c.drawPath(path, fill);
        fill.setColor(withAlpha(0x66FFFFFF, alpha));
        c.drawCircle(-noseW * 0.3f, noseY + noseH * 0.15f, noseH * 0.22f, fill);

        drawMouth(c, fill, line, path, s, u, noseY + 0.20f * u, alpha, t);
    }

    private static void drawEye(Canvas c, Paint fill, Paint line, Path path,
                                float ex, float ey, float r, String shape,
                                boolean left, float open, float alpha) {
        String eye = shape == null ? "round" : shape;
        c.save();
        c.translate(ex, ey);
        c.scale(1f, eye == "closed" || eye == "happy_arc" || eye == "crescent" ? 1f : open);

        fill.setColor(withAlpha(INK, alpha));
        line.setStyle(Paint.Style.STROKE);
        line.setColor(withAlpha(INK, alpha));
        line.setStrokeWidth(Math.max(1.2f, r * 0.42f));
        line.setStrokeCap(Paint.Cap.ROUND);

        RectF arc = new RectF(-r * 1.25f, -r * 0.85f, r * 1.25f, r * 1.05f);
        switch (eye) {
            case "happy_arc":
            case "crescent":
            case "closed": {
                float w = eye.equals("crescent") ? 0.30f : 0.40f;
                line.setStrokeWidth(Math.max(1.4f, r * w));
                RectF a = new RectF(-r * 1.2f, -r * 0.55f, r * 1.2f, r * 0.95f);
                c.drawArc(a, 200f, 140f, false, line);
                break;
            }
            case "wink": {
                if (left) {
                    c.drawCircle(0f, 0f, r, fill);
                    fill.setColor(withAlpha(0xEEFFFFFF, alpha));
                    c.drawCircle(-r * 0.30f, -r * 0.34f, r * 0.38f, fill);
                    c.drawCircle(r * 0.26f, r * 0.18f, r * 0.18f, fill);
                } else {
                    line.setStrokeWidth(Math.max(1.4f, r * 0.38f));
                    c.drawArc(arc, 200f, 140f, false, line);
                }
                break;
            }
            case "wide": {
                fill.setColor(withAlpha(0xFFFFFFFF, alpha));
                c.drawCircle(0f, 0f, r * 1.18f, fill);
                fill.setColor(withAlpha(INK, alpha));
                c.drawCircle(0f, r * 0.06f, r * 0.72f, fill);
                fill.setColor(withAlpha(0xEEFFFFFF, alpha));
                c.drawCircle(-r * 0.28f, -r * 0.26f, r * 0.30f, fill);
                c.drawCircle(r * 0.26f, r * 0.22f, r * 0.15f, fill);
                break;
            }
            case "half": {
                c.drawArc(new RectF(-r, -r * 0.9f, r, r), 0f, 180f, true, fill);
                line.setStrokeWidth(Math.max(1.2f, r * 0.20f));
                c.drawLine(-r, 0f, r, 0f, line);
                fill.setColor(withAlpha(0xEEFFFFFF, alpha));
                c.drawCircle(-r * 0.25f, r * 0.45f, r * 0.18f, fill);
                break;
            }
            case "squint": {
                RectF thin = new RectF(-r * 1.1f, -r * 0.34f, r * 1.1f, r * 0.34f);
                c.drawOval(thin, fill);
                break;
            }
            case "cross": {
                // >< 화난 눈: 왼눈은 '>', 오른눈은 '<'
                line.setStrokeWidth(Math.max(1.6f, r * 0.30f));
                float dir = left ? 1f : -1f;
                c.drawLine(-dir * r * 0.8f, -r * 0.8f, dir * r * 0.55f, 0f, line);
                c.drawLine(dir * r * 0.55f, 0f, -dir * r * 0.8f, r * 0.8f, line);
                break;
            }
            case "spiral": {
                line.setStrokeWidth(Math.max(1.1f, r * 0.16f));
                for (int i = 1; i <= 2; i++) {
                    c.drawCircle(0f, 0f, r * 0.36f * i, line);
                }
                c.drawLine(0f, 0f, r * 0.75f, 0f, line);
                break;
            }
            case "star": {
                fill.setColor(withAlpha(0xFFFFC93C, alpha));
                star(path, 0f, 0f, r * 1.15f, r * 0.48f, 5);
                c.drawPath(path, fill);
                break;
            }
            case "heart": {
                fill.setColor(withAlpha(0xFFFF4D7A, alpha));
                heart(path, 0f, 0f, r * 0.95f);
                c.drawPath(path, fill);
                fill.setColor(withAlpha(0x88FFFFFF, alpha));
                c.drawCircle(-r * 0.26f, -r * 0.26f, r * 0.16f, fill);
                break;
            }
            case "tear": {
                c.drawCircle(0f, 0f, r, fill);
                fill.setColor(withAlpha(0xEEFFFFFF, alpha));
                c.drawCircle(-r * 0.30f, -r * 0.34f, r * 0.34f, fill);
                c.drawCircle(r * 0.24f, r * 0.14f, r * 0.15f, fill);
                fill.setColor(withAlpha(0xCC8FD8FF, alpha));
                drop(path, r * 0.55f, r * 1.35f, r * 0.30f);
                c.drawPath(path, fill);
                break;
            }
            case "dot": {
                c.drawCircle(0f, 0f, r * 0.52f, fill);
                fill.setColor(withAlpha(0xAAFFFFFF, alpha));
                c.drawCircle(-r * 0.12f, -r * 0.14f, r * 0.14f, fill);
                break;
            }
            case "sparkle": {
                c.drawCircle(0f, 0f, r, fill);
                fill.setColor(withAlpha(0xEEFFFFFF, alpha));
                c.drawCircle(-r * 0.32f, -r * 0.34f, r * 0.40f, fill);
                c.drawCircle(r * 0.28f, r * 0.20f, r * 0.20f, fill);
                fill.setColor(withAlpha(0xCCFFFFFF, alpha));
                star(path, r * 0.55f, -r * 0.55f, r * 0.30f, r * 0.12f, 4);
                c.drawPath(path, fill);
                break;
            }
            default: { // round
                c.drawCircle(0f, 0f, r, fill);
                fill.setColor(withAlpha(0xEEFFFFFF, alpha));
                c.drawCircle(-r * 0.30f, -r * 0.34f, r * 0.38f, fill);
                c.drawCircle(r * 0.26f, r * 0.18f, r * 0.18f, fill);
            }
        }
        c.restore();
    }

    private static void drawMouth(Canvas c, Paint fill, Paint line, Path path, PetState s,
                                  float u, float y, float alpha, float t) {
        String mouth = s.mouth == null ? "cat" : s.mouth;
        float mw = 0.40f * u * Math.max(0.6f, Math.min(1.6f, s.mouthWidth));
        float open = Math.max(0f, Math.min(1f, s.mouthOpen));
        float mh = 0.10f * u + open * 0.26f * u;
        line.setStyle(Paint.Style.STROKE);
        line.setStrokeCap(Paint.Cap.ROUND);
        line.setStrokeWidth(Math.max(1.4f, 0.06f * u));
        line.setColor(withAlpha(INK, alpha));
        fill.setColor(withAlpha(INK, alpha));

        switch (mouth) {
            case "open_smile":
            case "grin": {
                float deep = mouth.equals("grin") ? 1.7f : 1.35f;
                path.reset();
                path.moveTo(-mw, y - mh * 0.15f);
                path.quadTo(0f, y + mh * deep, mw, y - mh * 0.15f);
                path.quadTo(0f, y - mh * 0.10f, -mw, y - mh * 0.15f);
                path.close();
                c.drawPath(path, fill);
                fill.setColor(withAlpha(TONGUE, alpha));
                c.drawOval(-mw * 0.48f, y + mh * 0.45f, mw * 0.48f, y + mh * 0.95f, fill);
                break;
            }
            case "small_o": {
                c.drawCircle(0f, y + mh * 0.25f, mw * 0.20f * (0.7f + open), fill);
                break;
            }
            case "gasp": {
                c.drawOval(-mw * 0.42f, y - mh * 0.25f, mw * 0.42f, y + mh * 1.25f, fill);
                break;
            }
            case "wavy": {
                path.reset();
                float step = mw * 0.5f;
                path.moveTo(-mw, y);
                path.quadTo(-step * 0.5f, y - mh * 0.9f, 0f, y);
                path.quadTo(step * 0.5f, y + mh * 0.9f, mw, y);
                c.drawPath(path, line);
                break;
            }
            case "flat": {
                c.drawLine(-mw * 0.6f, y, mw * 0.6f, y, line);
                break;
            }
            case "pout": {
                c.drawArc(new RectF(-mw * 0.55f, y - mh * 0.25f, mw * 0.55f, y + mh * 0.85f), 200f, 140f, false, line);
                break;
            }
            case "frown": {
                c.drawArc(new RectF(-mw * 0.65f, y - mh * 0.2f, mw * 0.65f, y + mh * 0.95f), 200f, 140f, false, line);
                break;
            }
            case "smirk": {
                c.drawArc(new RectF(-mw * 0.6f, y - mh * 0.5f, mw * 0.8f, y + mh * 0.7f), 200f, 100f, false, line);
                break;
            }
            case "tongue": {
                c.drawArc(new RectF(-mw, y - mh * 0.55f, mw, y + mh * 0.85f), 20f, 140f, false, line);
                fill.setColor(withAlpha(TONGUE, alpha));
                c.drawOval(-mw * 0.30f, y + mh * 0.10f, mw * 0.30f, y + mh * 0.95f, fill);
                break;
            }
            case "munch": {
                float chomp = 0.7f + 0.3f * (float) Math.abs(Math.sin(t * 4.0));
                c.drawArc(new RectF(-mw * 0.8f, y - mh * 0.3f, mw * 0.8f, y + mh * 1.1f * chomp), 20f, 140f, false, line);
                fill.setColor(withAlpha(TONGUE, alpha));
                c.drawOval(-mw * 0.22f, y + mh * 0.25f, mw * 0.22f, y + mh * 0.85f * chomp, fill);
                break;
            }
            case "yawn": {
                c.drawOval(-mw * 0.45f, y - mh * 0.1f, mw * 0.45f, y + mh * 1.5f, fill);
                fill.setColor(withAlpha(TONGUE, alpha));
                c.drawOval(-mw * 0.28f, y + mh * 0.75f, mw * 0.28f, y + mh * 1.35f, fill);
                break;
            }
            case "smile": {
                c.drawArc(new RectF(-mw * 0.9f, y - mh * 0.45f, mw * 0.9f, y + mh * 0.95f), 20f, 140f, false, line);
                break;
            }
            default: { // cat — ω
                float s2 = mw * 0.52f;
                path.reset();
                path.moveTo(-s2 * 2f, y - mh * 0.1f);
                path.quadTo(-s2, y + mh * 1.05f, 0f, y - mh * 0.05f);
                path.quadTo(s2, y + mh * 1.05f, s2 * 2f, y - mh * 0.1f);
                c.drawPath(path, line);
            }
        }
    }

    private static void drawCheeks(Canvas c, Paint fill, Paint line, Path path, PetState s,
                                   float u, float headY, float alpha) {
        String cheek = s.cheek == null ? "none" : s.cheek;
        float cy = headY + 0.34f * u;
        switch (cheek) {
            case "blush": {
                fill.setColor(withAlpha(BLUSH, alpha));
                c.drawOval(-1.06f * u, cy - 0.13f * u, -0.60f * u, cy + 0.13f * u, fill);
                c.drawOval(0.60f * u, cy - 0.13f * u, 1.06f * u, cy + 0.13f * u, fill);
                break;
            }
            case "sweat": {
                fill.setColor(withAlpha(0xDD8FD8FF, alpha));
                drop(path, 1.04f * u, headY + 0.02f * u, 0.15f * u);
                c.drawPath(path, fill);
                break;
            }
            case "anger": {
                line.setColor(withAlpha(0xFFE4565A, alpha));
                line.setStrokeWidth(Math.max(1.4f, 0.07f * u));
                float ax = 0.92f * u;
                float ay = headY - 0.62f * u;
                float sz = 0.16f * u;
                for (int k = 0; k < 4; k++) {
                    double a = Math.PI / 2 * k + Math.PI / 4;
                    c.drawLine(ax + (float) Math.cos(a) * sz * 0.35f, ay + (float) Math.sin(a) * sz * 0.35f,
                            ax + (float) Math.cos(a) * sz, ay + (float) Math.sin(a) * sz, line);
                }
                break;
            }
            case "shadow": {
                fill.setColor(withAlpha(0x33201A28, alpha));
                c.drawOval(-0.66f * u, headY + 0.12f * u, -0.24f * u, headY + 0.26f * u, fill);
                c.drawOval(0.24f * u, headY + 0.12f * u, 0.66f * u, headY + 0.26f * u, fill);
                break;
            }
            case "tear": {
                fill.setColor(withAlpha(0xDD8FD8FF, alpha));
                drop(path, -0.62f * u, headY + 0.42f * u, 0.20f * u);
                c.drawPath(path, fill);
                break;
            }
            default:
        }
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
            float orbit = u * (1.55f + 0.22f * (i % 3));
            float ex = cx + (float) Math.cos(angle) * orbit;
            float ey = cy - u * 0.9f + (float) Math.sin(angle) * orbit * 0.5f
                    + PetMath.rise(phase) * u * 1.4f;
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
                // 작은 북채 모양 닭다리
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
}
