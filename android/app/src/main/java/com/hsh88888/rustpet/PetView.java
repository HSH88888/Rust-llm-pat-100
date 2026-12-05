package com.hsh88888.rustpet;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.RadialGradient;
import android.graphics.RectF;
import android.graphics.Shader;
import android.graphics.Typeface;
import android.util.AttributeSet;
import android.view.View;

/**
 * 60fps 2D 펫 캔버스.
 *
 * 러스트가 내려준 100개 상태의 파라미터(눈·입·볼·이펙트·바운스·떨림·호흡·파동)를
 * 그대로 그린다. 말풍선은 없다. 표정과 색과 움직임이 전부다.
 */
public class PetView extends View {
    private static final int BG_TOP = 0xFFFFFBF2;

    private final Paint fill = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint line = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint glow = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint text = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Path path = new Path();
    private final Path clipPath = new Path();
    private final RectF rect = new RectF();
    private final RectF rect2 = new RectF();

    private PetState target = new PetState();
    private PetState shown = new PetState();
    private boolean circle = true;
    private boolean listening = false;
    private float listenLevel = 0f;

    private long startNanos = System.nanoTime();
    private long lastNanos = 0L;

    private Shader bodyShader;
    private int bodyShaderKey;
    private Shader bgShader;
    private int bgShaderKey;
    private Shader glowShader;
    private int glowShaderKey;
    private int lastW, lastH;

    public PetView(Context context) {
        super(context);
        init();
    }

    public PetView(Context context, AttributeSet attrs) {
        super(context, attrs);
        init();
    }

    private void init() {
        setLayerType(View.LAYER_TYPE_HARDWARE, null);
        fill.setStyle(Paint.Style.FILL);
        line.setStyle(Paint.Style.STROKE);
        line.setStrokeCap(Paint.Cap.ROUND);
        line.setStrokeJoin(Paint.Join.ROUND);
        glow.setStyle(Paint.Style.STROKE);
        glow.setStrokeCap(Paint.Cap.ROUND);
        text.setTypeface(Typeface.create(Typeface.DEFAULT, Typeface.BOLD));
        shown = target.copy();
    }

    public void setState(PetState s, boolean animate) {
        if (s == null) return;
        target = s;
        if (!animate) {
            shown = s.copy();
        }
        invalidate();
    }

    public PetState state() {
        return target;
    }

    public void setShape(boolean circle) {
        this.circle = circle;
        invalidate();
    }

    public boolean isCircle() {
        return circle;
    }

    public void setListening(boolean listening) {
        this.listening = listening;
        invalidate();
    }

    public boolean isListening() {
        return listening;
    }

    private float dp(float v) {
        return v * getResources().getDisplayMetrics().density;
    }

    @Override
    protected void onDraw(Canvas canvas) {
        super.onDraw(canvas);
        long now = System.nanoTime();
        float t = (now - startNanos) / 1_000_000_000f;
        float dt = lastNanos == 0 ? 0.016f : Math.min(0.06f, (now - lastNanos) / 1_000_000_000f);
        lastNanos = now;

        int w = getWidth();
        int h = getHeight();
        if (w == 0 || h == 0) return;
        if (w != lastW || h != lastH) {
            lastW = w;
            lastH = h;
            bodyShader = null;
            bgShader = null;
        }

        interpolate(dt);
        float listenTarget = listening ? 1f : 0f;
        listenLevel = PetMath.approach(listenLevel, listenTarget, 8f, dt);
        drawScene(canvas, t, w, h);
        postInvalidateOnAnimation();
    }

    private void interpolate(float dt) {
        shown.eyeSize = PetMath.approach(shown.eyeSize, target.eyeSize, 9f, dt);
        shown.eyeTilt = PetMath.approach(shown.eyeTilt, target.eyeTilt, 7f, dt);
        shown.eyeGap = PetMath.approach(shown.eyeGap, target.eyeGap, 7f, dt);
        shown.mouthOpen = PetMath.approach(shown.mouthOpen, target.mouthOpen, 9f, dt);
        shown.mouthWidth = PetMath.approach(shown.mouthWidth, target.mouthWidth, 7f, dt);
        shown.bounce = PetMath.approach(shown.bounce, target.bounce, 6f, dt);
        shown.tremor = PetMath.approach(shown.tremor, target.tremor, 6f, dt);
        shown.breathHz = PetMath.approach(shown.breathHz, target.breathHz, 3f, dt);
        shown.ripple = PetMath.approach(shown.ripple, target.ripple, 5f, dt);
        shown.tilt = PetMath.approach(shown.tilt, target.tilt, 6f, dt);
        shown.spin = PetMath.approach(shown.spin, target.spin, 4f, dt);
        shown.blinkRate = PetMath.approach(shown.blinkRate, target.blinkRate, 3f, dt);
        shown.color = lerpColor(shown.color, target.color, dt * 5f);
        shown.accent = lerpColor(shown.accent, target.accent, dt * 5f);
        shown.bg = lerpColor(shown.bg, target.bg, dt * 5f);
        shown.eye = target.eye;
        shown.mouth = target.mouth;
        shown.cheek = target.cheek;
        shown.effect = target.effect;
        shown.effectCount = target.effectCount;
    }

    private int[] lerpColor(int[] a, int[] b, float k) {
        float t = PetMath.clamp(k, 0f, 1f);
        return new int[]{
                Math.round(PetMath.lerp(a[0], b[0], t)),
                Math.round(PetMath.lerp(a[1], b[1], t)),
                Math.round(PetMath.lerp(a[2], b[2], t))
        };
    }

    private void buildFrame(int w, int h) {
        float pad = dp(8);
        clipPath.reset();
        if (circle) {
            float r = Math.min(w, h) / 2f - pad;
            clipPath.addCircle(w / 2f, h / 2f, r, Path.Direction.CW);
        } else {
            rect.set(pad, pad, w - pad, h - pad);
            float radius = Math.min(w, h) * 0.16f;
            clipPath.addRoundRect(rect, radius, radius, Path.Direction.CW);
        }
    }

    private void drawScene(Canvas canvas, float t, int w, int h) {
        buildFrame(w, h);
        float cx = w / 2f;
        float cy = h / 2f;
        float R = Math.min(w, h) / 2f - dp(8);

        canvas.save();
        canvas.clipPath(clipPath);

        drawBackground(canvas, t, w, h, R);
        drawRipples(canvas, t, cx, cy, R);
        if (listenLevel > 0.01f) drawListening(canvas, t, cx, cy, R);
        drawPet(canvas, t, cx, cy, R);
        drawEffects(canvas, t, cx, cy, R);

        canvas.restore();

        drawFrameStroke(canvas, t, w, h);
    }

    private void drawBackground(Canvas canvas, float t, int w, int h, float R) {
        int bg = PetMath.rgb(shown.bg, BG_TOP);
        int key = bg ^ (w * 31 + h);
        if (bgShader == null || bgShaderKey != key) {
            bgShader = new LinearGradient(0, 0, w, h,
                    PetMath.lighten(bg, 0.35f), bg, Shader.TileMode.CLAMP);
            bgShaderKey = key;
        }
        fill.setShader(bgShader);
        canvas.drawRect(0, 0, w, h, fill);
        fill.setShader(null);

        // 위쪽 부드러운 빛 (프레임마다 새로 만들지 않도록 캐시)
        int gkey = w * 31 + h * 7 + Math.round(R);
        if (glowShader == null || glowShaderKey != gkey) {
            glowShader = new RadialGradient(w * 0.32f, h * 0.18f, R * 1.2f,
                    0x44FFFFFF, 0x00FFFFFF, Shader.TileMode.CLAMP);
            glowShaderKey = gkey;
        }
        glow.setShader(glowShader);
        glow.setStyle(Paint.Style.FILL);
        canvas.drawCircle(w * 0.32f, h * 0.18f, R * 1.2f, glow);
        glow.setShader(null);
        glow.setStyle(Paint.Style.STROKE);
    }

    private void drawRipples(Canvas canvas, float t, float cx, float cy, float R) {
        float amount = PetMath.clamp(shown.ripple, 0f, 1f);
        if (amount <= 0.01f) return;
        int accent = PetMath.rgb(shown.accent, 0xFFFFE9A8);
        glow.setStrokeWidth(dp(1.6f));
        for (int i = 0; i < 4; i++) {
            float phase = PetMath.wavePhase(t, shown.breathHz, i, 4);
            float r = R * (0.18f + 0.92f * phase);
            float alpha = (1f - phase) * 0.30f * amount;
            glow.setColor(PetMath.withAlpha(accent, alpha));
            canvas.drawCircle(cx, cy, r, glow);
        }
    }

    private void drawFrameStroke(Canvas canvas, float t, int w, int h) {
        int color = PetMath.rgb(shown.color, 0xFFFFC440);
        int accent = PetMath.rgb(shown.accent, 0xFFFFEC96);
        line.setStrokeWidth(dp(3.2f));
        line.setColor(PetMath.withAlpha(PetMath.darken(color, 0.25f), 0.85f));
        buildFrame(w, h);
        canvas.drawPath(clipPath, line);
        // 안쪽 얇은 광택
        line.setStrokeWidth(dp(1f));
        line.setColor(PetMath.withAlpha(PetMath.lighten(accent, 0.5f), 0.7f));
        canvas.save();
        canvas.clipPath(clipPath);
        float pad = dp(12);
        if (circle) {
            canvas.drawCircle(w / 2f, h / 2f, Math.min(w, h) / 2f - dp(8) - pad * 0.4f, line);
        } else {
            rect2.set(pad, pad, w - pad, h - pad);
            float radius = Math.min(w, h) * 0.15f;
            canvas.drawRoundRect(rect2, radius, radius, line);
        }
        canvas.restore();
    }

    // ------------------------------------------------------------------ 펫 몸

    private void drawPet(Canvas canvas, float t, float cx, float cy, float R) {
        float bodyW = R * 1.22f;
        float bodyH = R * 1.12f;
        float bounce = PetMath.bounce(t, Math.max(0.4f, shown.breathHz * 0.9f), shown.bounce, 0f);
        float breathe = PetMath.breathe(t, shown.breathHz) * R * 0.014f;
        float shake = PetMath.tremor(t, shown.tremor) * R * 0.02f;
        float y = cy + dp(4) + breathe - bounce * R * 0.16f;
        float x = cx + shake;

        int color = PetMath.rgb(shown.color, 0xFFFFC440);
        int accent = PetMath.rgb(shown.accent, 0xFFFFEC96);
        int key = color ^ (accent * 7);
        if (bodyShader == null || bodyShaderKey != key) {
            bodyShader = new RadialGradient(0, 0, bodyW * 0.62f,
                    PetMath.lighten(accent, 0.25f), PetMath.darken(color, 0.10f), Shader.TileMode.CLAMP);
            bodyShaderKey = key;
        }

        // 그림자
        fill.setColor(0x22000000);
        canvas.drawOval(x - bodyW * 0.42f, y + bodyH * 0.40f,
                x + bodyW * 0.42f, y + bodyH * 0.52f, fill);

        canvas.save();
        canvas.rotate(shown.tilt, x, y);

        // 몸통(살짝 달걀형)
        float bw = bodyW / 2f;
        float bh = bodyH / 2f;
        path.reset();
        path.moveTo(x, y - bh);
        path.cubicTo(x + bw * 0.92f, y - bh * 0.92f, x + bw, y + bh * 0.35f, x, y + bh * 0.98f);
        path.cubicTo(x - bw, y + bh * 0.35f, x - bw * 0.92f, y - bh * 0.92f, x, y - bh);
        path.close();

        fill.setShader(bodyShader);
        canvas.save();
        canvas.translate(x, y);
        path.offset(-x, -y);
        canvas.drawPath(path, fill);
        path.offset(x, y);
        canvas.restore();
        fill.setShader(null);

        // 위쪽 하이라이트
        fill.setColor(PetMath.withAlpha(PetMath.lighten(accent, 0.65f), 0.55f));
        canvas.drawOval(x - bw * 0.52f, y - bh * 0.74f, x + bw * 0.02f, y - bh * 0.22f, fill);

        // 귀(듣는 중이면 살짝 커진다)
        drawEars(canvas, t, x, y, bw, bh);

        drawFace(canvas, t, x, y, bw, bh);
        canvas.restore();
    }

    private void drawEars(Canvas canvas, float t, float x, float y, float bw, float bh) {
        int accent = PetMath.rgb(shown.accent, 0xFFFFEC96);
        int color = PetMath.rgb(shown.color, 0xFFFFC440);
        float wobble = listenLevel * (float) Math.sin(t * 6f) * 0.12f;
        float size = 1f + listenLevel * 0.25f + wobble;
        fill.setColor(PetMath.withAlpha(PetMath.darken(color, 0.05f), 0.95f));
        canvas.save();
        canvas.rotate(-18f, x - bw * 0.52f, y - bh * 0.72f);
        canvas.drawOval(x - bw * 0.72f, y - bh * (0.95f * size),
                x - bw * 0.36f, y - bh * 0.55f, fill);
        canvas.restore();
        canvas.save();
        canvas.rotate(18f, x + bw * 0.52f, y - bh * 0.72f);
        canvas.drawOval(x + bw * 0.36f, y - bh * (0.95f * size),
                x + bw * 0.72f, y - bh * 0.55f, fill);
        canvas.restore();
        fill.setColor(PetMath.withAlpha(PetMath.lighten(accent, 0.3f), 0.9f));
        canvas.save();
        canvas.rotate(-18f, x - bw * 0.52f, y - bh * 0.72f);
        canvas.drawOval(x - bw * 0.66f, y - bh * (0.88f * size),
                x - bw * 0.42f, y - bh * 0.62f, fill);
        canvas.restore();
        canvas.save();
        canvas.rotate(18f, x + bw * 0.52f, y - bh * 0.72f);
        canvas.drawOval(x + bw * 0.42f, y - bh * (0.88f * size),
                x + bw * 0.66f, y - bh * 0.62f, fill);
        canvas.restore();
    }

    // ------------------------------------------------------------------ 얼굴

    private void drawFace(Canvas canvas, float t, float x, float y, float bw, float bh) {
        float blink = PetMath.blinkOpenness(t, shown.blinkRate);
        float eyeR = bw * 0.155f * PetMath.clamp(shown.eyeSize, 0.5f, 1.9f);
        float gap = bw * 0.40f * PetMath.clamp(shown.eyeGap, 0.8f, 1.3f);
        float eyeY = y - bh * 0.13f;

        drawEye(canvas, x - gap, eyeY, eyeR, shown.eye, true, blink);
        drawEye(canvas, x + gap, eyeY, eyeR, shown.eye, false, blink);

        drawCheek(canvas, x, y, bw, bh);
        drawMouth(canvas, x, y + bh * 0.34f, bw, t);
    }

    private void drawEye(Canvas canvas, float ex, float ey, float r, String shape, boolean left, float blink) {
        int color = 0xFF2E2634;
        float open = PetMath.clamp(blink, 0.06f, 1f);
        canvas.save();
        canvas.translate(ex, ey);
        canvas.rotate(shown.eyeTilt);
        canvas.scale(1f, open);

        fill.setColor(color);
        line.setColor(color);
        line.setStrokeWidth(Math.max(dp(2f), r * 0.42f));

        switch (shape == null ? "round" : shape) {
            case "happy_arc":
            case "crescent":
            case "closed": {
                rect.set(-r * 1.15f, -r * 0.7f, r * 1.15f, r * 0.95f);
                if (shape.equals("closed")) {
                    line.setStrokeWidth(Math.max(dp(2f), r * 0.34f));
                    canvas.drawArc(rect, 200f, 140f, false, line);
                } else {
                    canvas.drawArc(rect, 200f, 140f, false, line);
                }
                break;
            }
            case "wink": {
                if (left) {
                    canvas.drawCircle(0, 0, r, fill);
                    fill.setColor(0x99FFFFFF);
                    canvas.drawCircle(-r * 0.28f, -r * 0.32f, r * 0.34f, fill);
                } else {
                    rect.set(-r * 1.1f, -r * 0.7f, r * 1.1f, r * 0.85f);
                    canvas.drawArc(rect, 200f, 140f, false, line);
                }
                break;
            }
            case "wide": {
                fill.setColor(0xFFFFFFFF);
                canvas.drawCircle(0, 0, r * 1.12f, fill);
                fill.setColor(color);
                canvas.drawCircle(0, r * 0.05f, r * 0.68f, fill);
                fill.setColor(0xFFFFFFFF);
                canvas.drawCircle(-r * 0.28f, -r * 0.22f, r * 0.22f, fill);
                break;
            }
            case "half": {
                path.reset();
                rect2.set(-r, -r, r, r);
                path.addArc(rect2, 0f, 180f);
                path.close();
                canvas.drawPath(path, fill);
                line.setStrokeWidth(Math.max(dp(1.6f), r * 0.22f));
                canvas.drawLine(-r, 0, r, 0, line);
                break;
            }
            case "squint": {
                rect2.set(-r * 1.15f, -r * 0.36f, r * 1.15f, r * 0.36f);
                canvas.drawOval(rect2, fill);
                break;
            }
            case "cross": {
                line.setStrokeWidth(Math.max(dp(2.4f), r * 0.36f));
                canvas.drawLine(-r * 0.9f, -r * 0.9f, r * 0.9f, r * 0.9f, line);
                canvas.drawLine(-r * 0.9f, r * 0.9f, r * 0.9f, -r * 0.9f, line);
                break;
            }
            case "spiral": {
                line.setStrokeWidth(Math.max(dp(1.6f), r * 0.18f));
                for (int i = 1; i <= 2; i++) {
                    canvas.drawCircle(0, 0, r * 0.42f * i, line);
                }
                canvas.drawLine(0, 0, r * 0.8f, 0, line);
                break;
            }
            case "star": {
                fill.setColor(0xFFFFC93C);
                starPath(path, 0, 0, r * 1.2f, r * 0.5f, 5);
                canvas.drawPath(path, fill);
                fill.setColor(0x88FFFFFF);
                canvas.drawCircle(-r * 0.2f, -r * 0.2f, r * 0.18f, fill);
                break;
            }
            case "dot": {
                canvas.drawCircle(0, 0, r * 0.5f, fill);
                break;
            }
            case "tear": {
                canvas.drawCircle(0, 0, r, fill);
                fill.setColor(0xFF8FD8FF);
                dropPath(path, 0, r * 1.6f, r * 0.35f);
                canvas.drawPath(path, fill);
                break;
            }
            default: { // round
                canvas.drawCircle(0, 0, r, fill);
                fill.setColor(0x99FFFFFF);
                canvas.drawCircle(-r * 0.28f, -r * 0.32f, r * 0.34f, fill);
            }
        }
        canvas.restore();
    }

    private void drawMouth(Canvas canvas, float x, float y, float bw, float t) {
        int color = 0xFF2E2634;
        float mw = bw * 0.36f * PetMath.clamp(shown.mouthWidth, 0.6f, 1.6f);
        float open = PetMath.clamp(shown.mouthOpen, 0f, 1f);
        float mh = bw * (0.10f + open * 0.24f);
        line.setColor(color);
        line.setStrokeWidth(Math.max(dp(2f), bw * 0.045f));
        fill.setColor(color);

        switch (shown.mouth == null ? "smile" : shown.mouth) {
            case "open_smile":
            case "grin": {
                path.reset();
                path.moveTo(x - mw, y - mh * 0.15f);
                path.quadTo(x, y + mh * (shown.mouth.equals("grin") ? 1.5f : 1.2f), x + mw, y - mh * 0.15f);
                path.quadTo(x, y - mh * 0.05f, x - mw, y - mh * 0.15f);
                path.close();
                canvas.drawPath(path, fill);
                fill.setColor(0xFFF58FA0);
                canvas.drawOval(x - mw * 0.45f, y + mh * 0.35f, x + mw * 0.45f, y + mh * 0.95f, fill);
                break;
            }
            case "small_o": {
                canvas.drawCircle(x, y + mh * 0.2f, mw * 0.22f * (0.6f + open), fill);
                break;
            }
            case "gasp": {
                canvas.drawOval(x - mw * 0.42f, y - mh * 0.2f, x + mw * 0.42f, y + mh * 1.3f, fill);
                break;
            }
            case "wavy": {
                line.setStrokeWidth(Math.max(dp(2f), bw * 0.04f));
                path.reset();
                float step = mw * 0.5f;
                path.moveTo(x - mw, y);
                path.quadTo(x - step * 0.5f, y - mh * 0.8f, x, y);
                path.quadTo(x + step * 0.5f, y + mh * 0.8f, x + mw, y);
                canvas.drawPath(path, line);
                break;
            }
            case "flat": {
                canvas.drawLine(x - mw * 0.6f, y, x + mw * 0.6f, y, line);
                break;
            }
            case "pout": {
                rect.set(x - mw * 0.55f, y - mh * 0.7f, x + mw * 0.55f, y + mh * 0.6f);
                canvas.drawArc(rect, 200f, 140f, false, line);
                break;
            }
            case "frown": {
                rect.set(x - mw * 0.7f, y - mh * 0.8f, x + mw * 0.7f, y + mh * 0.8f);
                canvas.drawArc(rect, 200f, 140f, false, line);
                break;
            }
            case "cat": {
                float r = mw * 0.5f;
                rect.set(x - r * 1.0f, y - r * 0.5f, x, y + r * 0.6f);
                canvas.drawArc(rect, 20f, 140f, false, line);
                rect.set(x, y - r * 0.5f, x + r * 1.0f, y + r * 0.6f);
                canvas.drawArc(rect, 20f, 140f, false, line);
                break;
            }
            case "tongue": {
                rect.set(x - mw, y - mh * 0.8f, x + mw, y + mh * 0.9f);
                canvas.drawArc(rect, 20f, 140f, false, line);
                fill.setColor(0xFFF58FA0);
                canvas.drawOval(x - mw * 0.28f, y + mh * 0.15f, x + mw * 0.28f, y + mh * 0.95f, fill);
                break;
            }
            default: { // smile
                rect.set(x - mw, y - mh * 0.75f, x + mw, y + mh * 0.9f);
                canvas.drawArc(rect, 20f, 140f, false, line);
            }
        }
    }

    private void drawCheek(Canvas canvas, float x, float y, float bw, float bh) {
        String cheek = shown.cheek == null ? "none" : shown.cheek;
        if (cheek.equals("none")) return;
        float cy = y + bh * 0.16f;
        switch (cheek) {
            case "blush": {
                fill.setColor(0x55FF7FA0);
                canvas.drawOval(x - bw * 0.62f, cy - bh * 0.10f, x - bw * 0.28f, cy + bh * 0.10f, fill);
                canvas.drawOval(x + bw * 0.28f, cy - bh * 0.10f, x + bw * 0.62f, cy + bh * 0.10f, fill);
                break;
            }
            case "sweat": {
                fill.setColor(0xCC8FD8FF);
                dropPath(path, x + bw * 0.56f, y - bh * 0.38f, bw * 0.075f);
                canvas.drawPath(path, fill);
                break;
            }
            case "anger": {
                int red = 0xFFE4565A;
                line.setColor(red);
                line.setStrokeWidth(Math.max(dp(2f), bw * 0.045f));
                float ax = x + bw * 0.52f;
                float ay = y - bh * 0.52f;
                float s = bw * 0.10f;
                canvas.drawLine(ax - s, ay - s, ax + s, ay - s, line);
                canvas.drawLine(ax + s, ay - s, ax + s, ay + s, line);
                canvas.drawLine(ax + s, ay + s, ax - s, ay + s, line);
                canvas.drawLine(ax - s, ay + s, ax - s, ay - s, line);
                break;
            }
            case "shadow": {
                fill.setColor(0x332E2634);
                canvas.drawOval(x - bw * 0.42f, y - bh * 0.02f, x - bw * 0.12f, y + bh * 0.10f, fill);
                canvas.drawOval(x + bw * 0.12f, y - bh * 0.02f, x + bw * 0.42f, y + bh * 0.10f, fill);
                break;
            }
            case "tear": {
                fill.setColor(0xDD8FD8FF);
                dropPath(path, x - bw * 0.34f, y + bh * 0.10f, bw * 0.09f);
                canvas.drawPath(path, fill);
                break;
            }
            default:
        }
    }

    // ------------------------------------------------------------------ 이펙트

    private void drawEffects(Canvas canvas, float t, float cx, float cy, float R) {
        String effect = shown.effect == null ? "none" : shown.effect;
        int n = Math.min(8, shown.effectCount);
        if (effect.equals("none") || n <= 0) return;

        for (int i = 0; i < n; i++) {
            float phase = ((t * 0.16f) + i * (1f / n)) % 1f;
            float angle = (float) (i * 2.399 + (shown.spin > 0.3f ? t * 1.6f : 0));
            float orbit = R * (0.62f + 0.10f * (i % 3));
            float ex = cx + (float) Math.cos(angle) * orbit;
            float ey = cy - R * 0.10f + (float) Math.sin(angle) * orbit * 0.55f
                    + PetMath.rise(phase) * R * 0.45f;
            float alpha = PetMath.fadeInOut(phase) * 0.92f;
            float scale = (0.65f + 0.35f * (float) Math.sin(t * 2.4f + i)) * R * 0.055f;
            drawEffect(canvas, effect, ex, ey, scale, alpha, t + i, angle);
        }
    }

    private void drawEffect(Canvas canvas, String effect, float x, float y, float s,
                            float alpha, float t, float angle) {
        int color;
        switch (effect) {
            case "heart":
                fill.setColor(PetMath.withAlpha(0xFFFF6F91, alpha));
                heartPath(path, x, y, s);
                canvas.drawPath(path, fill);
                return;
            case "note":
                color = 0xFF5B6EE1;
                fill.setColor(PetMath.withAlpha(color, alpha));
                canvas.drawCircle(x - s * 0.25f, y + s * 0.35f, s * 0.42f, fill);
                line.setColor(PetMath.withAlpha(color, alpha));
                line.setStrokeWidth(Math.max(dp(1.5f), s * 0.18f));
                canvas.drawLine(x + s * 0.12f, y + s * 0.3f, x + s * 0.12f, y - s * 0.9f, line);
                canvas.drawLine(x + s * 0.12f, y - s * 0.9f, x + s * 0.75f, y - s * 0.65f, line);
                return;
            case "question":
                text.setColor(PetMath.withAlpha(0xFF8A63D2, alpha));
                text.setTextSize(s * 2.1f);
                text.setTextAlign(Paint.Align.CENTER);
                canvas.drawText("?", x, y, text);
                return;
            case "bolt": {
                fill.setColor(PetMath.withAlpha(0xFFFFC93C, alpha));
                path.reset();
                path.moveTo(x, y - s);
                path.lineTo(x + s * 0.7f, y - s * 0.1f);
                path.lineTo(x + s * 0.15f, y - s * 0.1f);
                path.lineTo(x + s * 0.5f, y + s);
                path.lineTo(x - s * 0.65f, y - s * 0.35f);
                path.lineTo(x - s * 0.05f, y - s * 0.35f);
                path.close();
                canvas.drawPath(path, fill);
                return;
            }
            case "zzz": {
                text.setColor(PetMath.withAlpha(0xFF6B6B95, alpha));
                text.setTextAlign(Paint.Align.CENTER);
                text.setTextSize(s * (1.0f + 0.45f * (t % 1f)));
                canvas.drawText("z", x, y, text);
                return;
            }
            case "sparkle": {
                line.setColor(PetMath.withAlpha(0xFFFFF3A6, alpha));
                line.setStrokeWidth(Math.max(dp(1.2f), s * 0.22f));
                canvas.drawLine(x - s * 0.8f, y, x + s * 0.8f, y, line);
                canvas.drawLine(x, y - s * 0.8f, x, y + s * 0.8f, line);
                canvas.drawLine(x - s * 0.4f, y - s * 0.4f, x + s * 0.4f, y + s * 0.4f, line);
                canvas.drawLine(x - s * 0.4f, y + s * 0.4f, x + s * 0.4f, y - s * 0.4f, line);
                return;
            }
            case "star": {
                fill.setColor(PetMath.withAlpha(0xFFFFD34D, alpha));
                canvas.save();
                canvas.rotate((float) Math.toDegrees(angle) + t * 40f, x, y);
                starPath(path, x, y, s * 1.1f, s * 0.45f, 5);
                canvas.drawPath(path, fill);
                canvas.restore();
                return;
            }
            case "drop": {
                fill.setColor(PetMath.withAlpha(0xFF8FD8FF, alpha));
                dropPath(path, x, y, s * 0.85f);
                canvas.drawPath(path, fill);
                return;
            }
            case "anger": {
                line.setColor(PetMath.withAlpha(0xFFE4565A, alpha));
                line.setStrokeWidth(Math.max(dp(1.6f), s * 0.24f));
                for (int k = 0; k < 4; k++) {
                    double a = Math.PI / 2 * k + Math.PI / 4;
                    canvas.drawLine(x + (float) Math.cos(a) * s * 0.35f,
                            y + (float) Math.sin(a) * s * 0.35f,
                            x + (float) Math.cos(a) * s,
                            y + (float) Math.sin(a) * s, line);
                }
                return;
            }
            case "cloud": {
                fill.setColor(PetMath.withAlpha(0xFFB7C2D6, alpha));
                canvas.drawCircle(x - s * 0.6f, y, s * 0.6f, fill);
                canvas.drawCircle(x, y - s * 0.3f, s * 0.75f, fill);
                canvas.drawCircle(x + s * 0.6f, y, s * 0.6f, fill);
                canvas.drawRect(x - s * 0.6f, y, x + s * 0.6f, y + s * 0.55f, fill);
                return;
            }
            default:
        }
    }

    private void drawListening(Canvas canvas, float t, float cx, float cy, float R) {
        int accent = PetMath.rgb(shown.accent, 0xFFFFEC96);
        glow.setStrokeWidth(dp(2f));
        for (int i = 0; i < 3; i++) {
            float phase = ((t * 0.7f) + i / 3f) % 1f;
            float r = R * (0.35f + 1.0f * phase);
            float alpha = (1f - phase) * 0.45f * listenLevel;
            glow.setColor(PetMath.withAlpha(accent, alpha));
            canvas.drawCircle(cx, cy, r, glow);
        }
        // 상단 마이크 표시
        fill.setColor(PetMath.withAlpha(0xFFFFFFFF, 0.75f * listenLevel));
        float bx = cx - dp(18);
        float by = cy - R * 0.72f;
        for (int i = 0; i < 4; i++) {
            float h = dp(6f + 10f * Math.abs((float) Math.sin(t * 5f + i * 0.8f)));
            canvas.drawRoundRect(bx + i * dp(10), by - h / 2, bx + i * dp(10) + dp(5), by + h / 2,
                    dp(2), dp(2), fill);
        }
    }

    // ------------------------------------------------------------------ 도형 헬퍼

    private void heartPath(Path p, float x, float y, float s) {
        p.reset();
        p.moveTo(x, y + s * 0.85f);
        p.cubicTo(x - s * 1.25f, y - s * 0.15f, x - s * 0.55f, y - s * 1.0f, x, y - s * 0.35f);
        p.cubicTo(x + s * 0.55f, y - s * 1.0f, x + s * 1.25f, y - s * 0.15f, x, y + s * 0.85f);
        p.close();
    }

    private void starPath(Path p, float x, float y, float outer, float inner, int points) {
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

    private void dropPath(Path p, float x, float y, float s) {
        p.reset();
        p.moveTo(x, y - s * 1.3f);
        p.cubicTo(x + s * 1.0f, y - s * 0.2f, x + s * 0.75f, y + s * 0.8f, x, y + s * 0.8f);
        p.cubicTo(x - s * 0.75f, y + s * 0.8f, x - s * 1.0f, y - s * 0.2f, x, y - s * 1.3f);
        p.close();
    }
}
