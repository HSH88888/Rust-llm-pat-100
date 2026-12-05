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
import android.util.AttributeSet;
import android.view.MotionEvent;
import android.view.ScaleGestureDetector;
import android.view.View;

import java.util.ArrayList;
import java.util.List;

/**
 * 60fps 3D 펫 월드 캔버스 (외부 3D 라이브러리 없이 직접 투영).
 *
 * 10마리의 월-E풍 소형 탐사 로봇이 캐터필러로 바닥 위를 굴러 다니고, 가까워지면 서로 마주 본다.
 * 손가락으로 드래그해 공간을 돌리고, 두 손가락으로 확대/축소하며, 펫을 탭해 고른다.
 * 원형/사각형 디스플레이 프레임은 그대로 유지된다.
 */
public class PetView extends View {
    public interface OnPetTap {
        void onPetTap(int petIndex);
    }

    private final Paint fill = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint line = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint glow = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint text = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Path path = new Path();
    private final Path clipPath = new Path();
    private final RectF rect = new RectF();
    private final RectF rect2 = new RectF();

    private final List<WorldPet> pets = new ArrayList<>();
    private int selected = 0;
    private boolean circle = true;
    private boolean focus = false;
    private boolean listening = false;
    private PetState single = null;
    private float listenLevel = 0f;

    private float camYaw = 0.55f;
    private float camPitch = 0.42f;
    private float camZoom = 1f;
    private float downX, downY;
    private float lastX, lastY;
    private boolean dragging;
    private long downAt;
    private ScaleGestureDetector scaleDetector;

    private OnPetTap tapListener;

    private long startNanos = System.nanoTime();
    private long lastNanos = 0L;
    private int lastW, lastH;
    private Shader bgShader;
    private int bgKey;

    // 투영 결과 재사용 버퍼(프레임당 할당 없이)
    private final float[] sx = new float[16];
    private final float[] sy = new float[16];
    private final float[] depth = new float[16];
    private final float[] persp = new float[16];
    private final Integer[] order = new Integer[16];

    public PetView(Context context) {
        super(context);
        init(context);
    }

    public PetView(Context context, AttributeSet attrs) {
        super(context, attrs);
        init(context);
    }

    private void init(Context context) {
        setLayerType(View.LAYER_TYPE_HARDWARE, null);
        fill.setStyle(Paint.Style.FILL);
        line.setStyle(Paint.Style.STROKE);
        line.setStrokeCap(Paint.Cap.ROUND);
        line.setStrokeJoin(Paint.Join.ROUND);
        glow.setStyle(Paint.Style.STROKE);
        glow.setStrokeCap(Paint.Cap.ROUND);
        text.setTypeface(android.graphics.Typeface.create(android.graphics.Typeface.DEFAULT, android.graphics.Typeface.BOLD));
        scaleDetector = new ScaleGestureDetector(context, new ScaleGestureDetector.SimpleOnScaleGestureListener() {
            @Override
            public boolean onScale(ScaleGestureDetector d) {
                camZoom = PetMath.clamp(camZoom * d.getScaleFactor(), 0.6f, 2.2f);
                invalidate();
                return true;
            }
        });
    }

    public void setOnPetTap(OnPetTap listener) {
        this.tapListener = listener;
    }

    /** 가르치기 미리보기 — 이 한 상태만 크게 보여 준다. */
    public void setSingleState(PetState s) {
        this.single = s;
        invalidate();
    }

    public void setWorld(WorldSnapshot w, boolean animate) {
        if (w == null || !w.ok) return;
        if (pets.size() != w.pets.size()) {
            pets.clear();
            pets.addAll(w.pets);
            for (WorldPet p : pets) {
                p.shownX = p.x;
                p.shownZ = p.z;
                p.shownYaw = p.yaw;
            }
        } else {
            for (int i = 0; i < pets.size(); i++) {
                WorldPet old = pets.get(i);
                WorldPet fresh = w.pets.get(i);
                fresh.shownX = animate ? old.shownX : fresh.x;
                fresh.shownZ = animate ? old.shownZ : fresh.z;
                fresh.shownYaw = animate ? old.shownYaw : fresh.yaw;
                pets.set(i, fresh);
            }
        }
        selected = Math.max(0, Math.min(pets.size() - 1, w.selected));
        invalidate();
    }

    public WorldPet pet(int i) {
        if (pets.isEmpty()) return null;
        return pets.get(Math.max(0, Math.min(pets.size() - 1, i)));
    }

    public int selected() {
        return selected;
    }

    public void select(int i) {
        if (pets.isEmpty()) return;
        selected = Math.max(0, Math.min(pets.size() - 1, i));
        invalidate();
    }

    public void setShape(boolean circle) {
        this.circle = circle;
        invalidate();
    }

    public boolean isCircle() {
        return circle;
    }

    public void setFocus(boolean focus) {
        this.focus = focus;
        invalidate();
    }

    public boolean isFocus() {
        return focus;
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

    // ------------------------------------------------------------ 입력

    @Override
    public boolean onTouchEvent(MotionEvent e) {
        scaleDetector.onTouchEvent(e);
        switch (e.getActionMasked()) {
            case MotionEvent.ACTION_DOWN:
                downX = lastX = e.getX();
                downY = lastY = e.getY();
                downAt = System.currentTimeMillis();
                dragging = false;
                return true;
            case MotionEvent.ACTION_MOVE:
                if (!scaleDetector.isInProgress()) {
                    float dx = e.getX() - lastX;
                    float dy = e.getY() - lastY;
                    if (Math.abs(e.getX() - downX) > dp(6) || Math.abs(e.getY() - downY) > dp(6)) {
                        dragging = true;
                    }
                    camYaw += dx * 0.010f;
                    camPitch = PetMath.clamp(camPitch + dy * 0.006f, 0.10f, 1.05f);
                    lastX = e.getX();
                    lastY = e.getY();
                    invalidate();
                }
                return true;
            case MotionEvent.ACTION_UP:
                long took = System.currentTimeMillis() - downAt;
                if (!dragging && took < 450) {
                    pickAt(e.getX(), e.getY());
                }
                dragging = false;
                return true;
            default:
                return super.onTouchEvent(e);
        }
    }

    private void pickAt(float x, float y) {
        int w = getWidth();
        int h = getHeight();
        if (w == 0 || h == 0) return;
        float cx = w / 2f;
        float cy = h / 2f;
        float R = Math.min(w, h) / 2f - dp(8);
        computeProjection(cx, cy, R);
        int best = -1;
        float bestD = 0f;
        for (int i = 0; i < pets.size(); i++) {
            // 로봇 몸통 중심 — 발바닥에서 위로 1.2u (헤드 -1.4u ~ 궤도 +1.6u 의 가운데)
            float u = R * 0.050f * persp[i] * camZoom;
            float px = sx[i];
            float py = sy[i] - 1.2f * u;
            float d = (float) Math.hypot(x - px, y - py);
            float reach = Math.max(dp(44), 3.0f * u);
            if (d < reach && (best < 0 || d < bestD)) {
                bestD = d;
                best = i;
            }
        }
        if (best >= 0) {
            selected = best;
            invalidate();
            if (tapListener != null) tapListener.onPetTap(best);
        }
    }

    // ------------------------------------------------------------ 그리기

    private void computeProjection(float cx, float cy, float R) {
        float cyaw = (float) Math.cos(camYaw);
        float syaw = (float) Math.sin(camYaw);
        float cp = (float) Math.cos(camPitch);
        float sp = (float) Math.sin(camPitch);
        float scale = R * 0.42f * camZoom;
        float dist = 5.6f;
        float floorY = cy + R * 0.16f;
        int n = pets.size();
        for (int i = 0; i < n; i++) {
            WorldPet p = pets.get(i);
            float x1 = p.shownX * cyaw - p.shownZ * syaw;
            float z1 = p.shownX * syaw + p.shownZ * cyaw;
            float y2 = -p.y * cp - z1 * sp;
            float z2 = -p.y * sp + z1 * cp;
            float k = dist / Math.max(0.5f, dist + z2);
            sx[i] = cx + x1 * scale * k;
            sy[i] = floorY + y2 * scale * k;
            depth[i] = z2;
            persp[i] = k;
        }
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
            bgShader = null;
        }

        for (WorldPet p : pets) {
            p.shownX = PetMath.approach(p.shownX, p.x, 4.5f, dt);
            p.shownZ = PetMath.approach(p.shownZ, p.z, 4.5f, dt);
            p.shownYaw = PetMath.approach(p.shownYaw, p.yaw, 5f, dt);
        }
        listenLevel = PetMath.approach(listenLevel, listening ? 1f : 0f, 8f, dt);

        float cx = w / 2f;
        float cy = h / 2f;
        float R = Math.min(w, h) / 2f - dp(8);
        buildFrame(w, h);

        canvas.save();
        canvas.clipPath(clipPath);
        drawBackground(canvas, t, w, h, R);
        if (single != null) {
            drawSingle(canvas, t, cx, cy, R);
        } else if (focus) {
            drawFocus(canvas, t, cx, cy, R);
        } else {
            computeProjection(cx, cy, R);
            drawFloor(canvas, cx, cy, R);
            drawWorld(canvas, t, cx, cy, R);
        }
        if (listenLevel > 0.01f) drawListening(canvas, t, cx, cy, R);
        canvas.restore();
        drawFrameStroke(canvas, w, h);
        postInvalidateOnAnimation();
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

    private int stateColor() {
        WorldPet p = pet(selected);
        if (p == null) return 0xFFFFC440;
        return PetArt.rgb(p.state.color, 0xFFFFC440);
    }

    private int stateBG() {
        WorldPet p = pet(selected);
        if (p == null) return 0xFFFFF7DE;
        return PetArt.rgb(p.state.bg, 0xFFFFF7DE);
    }

    private void drawBackground(Canvas canvas, float t, int w, int h, float R) {
        int bg = stateBG();
        int key = bg ^ (w * 31 + h);
        if (bgShader == null || bgKey != key) {
            int top = PetArt.lighten(bg, 0.45f);
            bgShader = new LinearGradient(0, 0, w * 0.7f, h,
                    top, bg, Shader.TileMode.CLAMP);
            bgKey = key;
        }
        fill.setShader(bgShader);
        canvas.drawRect(0, 0, w, h, fill);
        fill.setShader(null);

        // 가운데 은은한 빛
        int accent = PetArt.rgb(pet(selected) == null ? null : pet(selected).accent, 0xFFFFEC96);
        glow.setStyle(Paint.Style.FILL);
        glow.setColor(PetArt.withAlpha(PetArt.lighten(accent, 0.6f), 0.35f));
        canvas.drawCircle(w * 0.5f, h * 0.28f, R * 0.95f, glow);
        glow.setStyle(Paint.Style.STROKE);
    }

    private void drawFloor(Canvas canvas, float cx, float cy, float R) {
        float cyaw = (float) Math.cos(camYaw);
        float syaw = (float) Math.sin(camYaw);
        float cp = (float) Math.cos(camPitch);
        float sp = (float) Math.sin(camPitch);
        float scale = R * 0.42f * camZoom;
        float dist = 5.6f;
        float floorY = cy + R * 0.16f;
        int accent = PetArt.rgb(pet(selected) == null ? null : pet(selected).accent, 0xFFFFE9A8);

        // 바닥 원판
        path.reset();
        int seg = 28;
        for (int i = 0; i <= seg; i++) {
            double a = i * Math.PI * 2 / seg;
            float wx = (float) Math.cos(a) * 2.55f;
            float wz = (float) Math.sin(a) * 2.55f;
            float x1 = wx * cyaw - wz * syaw;
            float z1 = wx * syaw + wz * cyaw;
            float y2 = -z1 * sp;
            float z2 = z1 * cp;
            float k = dist / Math.max(0.5f, dist + z2);
            float px = cx + x1 * scale * k;
            float py = floorY + y2 * scale * k;
            if (i == 0) path.moveTo(px, py);
            else path.lineTo(px, py);
        }
        path.close();
        fill.setColor(PetArt.withAlpha(PetArt.lighten(accent, 0.72f), 0.55f));
        canvas.drawPath(path, fill);
        line.setStrokeWidth(dp(1.2f));
        line.setColor(PetArt.withAlpha(PetArt.darken(accent, 0.10f), 0.55f));
        canvas.drawPath(path, line);

        // 격자
        line.setStrokeWidth(dp(0.9f));
        for (int g = -4; g <= 4; g++) {
            float gx = g * 0.62f;
            for (int seg2 = 0; seg2 < 2; seg2++) {
                float ax;
                float az;
                float bx2;
                float bz;
                if (seg2 == 0) {
                    ax = gx;
                    az = -2.55f;
                    bx2 = gx;
                    bz = 2.55f;
                } else {
                    ax = -2.55f;
                    az = gx;
                    bx2 = 2.55f;
                    bz = gx;
                }
                float[] a = project(ax, az, cx, floorY, scale, cyaw, syaw, cp, sp, dist);
                float[] b = project(bx2, bz, cx, floorY, scale, cyaw, syaw, cp, sp, dist);
                float alpha = 0.10f + 0.10f * (1f - Math.min(1f, Math.abs(a[2]) / 4f));
                line.setColor(PetArt.withAlpha(PetArt.darken(accent, 0.25f), alpha));
                canvas.drawLine(a[0], a[1], b[0], b[1], line);
            }
        }

        // 선택된 펫 발밑 링
        WorldPet sel = pet(selected);
        if (sel != null && selected < pets.size()) {
            float x1 = sel.shownX * cyaw - sel.shownZ * syaw;
            float z1 = sel.shownX * syaw + sel.shownZ * cyaw;
            float y2 = -z1 * sp;
            float z2 = z1 * cp;
            float k = dist / Math.max(0.5f, dist + z2);
            float px = cx + x1 * scale * k;
            float py = floorY + y2 * scale * k;
            float rx = R * 0.085f * k;
            glow.setStrokeWidth(dp(2.4f));
            glow.setColor(PetArt.withAlpha(stateColor(), 0.75f));
            canvas.drawOval(px - rx, py - rx * 0.36f, px + rx, py + rx * 0.36f, glow);
        }
    }

    private float[] project(float wx, float wz, float cx, float floorY, float scale,
                            float cyaw, float syaw, float cp, float sp, float dist) {
        float x1 = wx * cyaw - wz * syaw;
        float z1 = wx * syaw + wz * cyaw;
        float y2 = -z1 * sp;
        float z2 = z1 * cp;
        float k = dist / Math.max(0.5f, dist + z2);
        return new float[]{cx + x1 * scale * k, floorY + y2 * scale * k, z2};
    }

    private void drawWorld(Canvas canvas, float t, float cx, float cy, float R) {
        int n = pets.size();
        if (n == 0) return;
        for (int i = 0; i < n; i++) order[i] = i;
        // 먼 펫부터(z 큰 것부터) 그린다 — 깊이 정렬
        for (int a = 1; a < n; a++) {
            Integer key = order[a];
            int b = a - 1;
            while (b >= 0 && depth[order[b]] < depth[key]) {
                order[b + 1] = order[b];
                b--;
            }
            order[b + 1] = key;
        }

        for (int idx = 0; idx < n; idx++) {
            int i = order[idx];
            WorldPet p = pets.get(i);
            float k = persp[i];
            float u = R * 0.050f * k * camZoom;
            float alpha = PetMath.clamp(0.68f + 0.32f * k, 0.55f, 1f);
            float bob = (float) Math.sin(t * (1.6 + p.state.bounce * 2.2) + i) * u * 0.10f * p.state.bounce;
            float px = sx[i];
            float py = sy[i] - 1.62f * u + bob;
            PetArt.draw(canvas, fill, line, text, path, p.state, PetArt.rgb(p.color, 0xFFFFC48C),
                    PetArt.rgb(p.accent, 0xFFFFE7C0), px, py, u, alpha, t + i * 0.7f);
            PetArt.drawEffects(canvas, fill, line, text, path, p.state, px, py - u * 0.2f, u, t + i, alpha);
            if (i == selected) {
                line.setStrokeWidth(dp(2.2f));
                line.setColor(PetArt.withAlpha(stateColor(), 0.9f));
                canvas.drawCircle(px, py - 1.15f * u, 1.34f * u, line);
            }
        }
    }

    private void drawSingle(Canvas canvas, float t, float cx, float cy, float R) {
        float u = R * 0.26f;
        PetArt.draw(canvas, fill, line, text, path, single, PetArt.rgb(single.color, 0xFFFFC48C),
                PetArt.rgb(single.accent, 0xFFFFE7C0), cx, cy + R * 0.32f, u, 1f, t);
        PetArt.drawEffects(canvas, fill, line, text, path, single, cx, cy + R * 0.32f, u, t, 1f);
    }

    private void drawFocus(Canvas canvas, float t, float cx, float cy, float R) {
        WorldPet p = pet(selected);
        if (p == null) return;
        float u = R * 0.30f;
        float bob = (float) Math.sin(t * (1.2 + p.state.breathHz * 1.4)) * u * 0.05f * (0.4f + p.state.bounce);
        PetArt.draw(canvas, fill, line, text, path, p.state, PetArt.rgb(p.color, 0xFFFFC48C),
                PetArt.rgb(p.accent, 0xFFFFE7C0), cx, cy + R * 0.30f + bob, u, 1f, t);
        PetArt.drawEffects(canvas, fill, line, text, path, p.state, cx, cy + R * 0.30f + bob, u, t, 1f);

        // 이름표
        text.setTextAlign(Paint.Align.CENTER);
        text.setColor(0xCC3A2E3C);
        text.setTextSize(R * 0.085f);
        canvas.drawText(p.name, cx, cy - R * 0.62f, text);
        text.setTextSize(R * 0.052f);
        text.setColor(0x993A2E3C);
        canvas.drawText(p.personality + " · " + p.state.name, cx, cy - R * 0.52f, text);
    }

    private void drawListening(Canvas canvas, float t, float cx, float cy, float R) {
        int accent = PetArt.rgb(pet(selected) == null ? null : pet(selected).accent, 0xFFFFEC96);
        glow.setStrokeWidth(dp(2f));
        for (int i = 0; i < 3; i++) {
            float phase = ((t * 0.7f) + i / 3f) % 1f;
            float r = R * (0.35f + 1.0f * phase);
            float alpha = (1f - phase) * 0.45f * listenLevel;
            glow.setColor(PetArt.withAlpha(accent, alpha));
            canvas.drawCircle(cx, cy, r, glow);
        }
    }

    private void drawFrameStroke(Canvas canvas, int w, int h) {
        int color = stateColor();
        int accent = PetArt.rgb(pet(selected) == null ? null : pet(selected).accent, 0xFFFFEC96);
        line.setStrokeWidth(dp(3.2f));
        line.setColor(PetArt.withAlpha(PetArt.darken(color, 0.25f), 0.85f));
        buildFrame(w, h);
        canvas.drawPath(clipPath, line);
        line.setStrokeWidth(dp(1f));
        line.setColor(PetArt.withAlpha(PetArt.lighten(accent, 0.5f), 0.7f));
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
}
