package com.hsh88888.rustpet;

/** 화면 애니메이션에 쓰는 순수 계산 함수. 안드로이드에 기대지 않아 단위 테스트가 쉽다. */
public final class PetMath {
    private PetMath() {
    }

    public static float clamp(float v, float lo, float hi) {
        return v < lo ? lo : (v > hi ? hi : v);
    }

    public static float lerp(float a, float b, float t) {
        return a + (b - a) * clamp(t, 0f, 1f);
    }

    /** 프레임률에 상관없이 목표로 부드럽게 다가간다(지수 감쇠). */
    public static float approach(float current, float target, float rate, float dt) {
        float k = 1f - (float) Math.exp(-Math.max(0f, rate) * Math.max(0f, dt));
        return current + (target - current) * clamp(k, 0f, 1f);
    }

    /** 0→1 되감기 곡선(살짝 지나쳤다 돌아옴). */
    public static float easeOutBack(float t) {
        float c = 1.70158f;
        float x = t - 1f;
        return 1f + (c + 1f) * x * x * x + c * x * x;
    }

    public static float easeInOut(float t) {
        t = clamp(t, 0f, 1f);
        return t < 0.5f ? 2f * t * t : 1f - (float) Math.pow(-2f * t + 2f, 2) / 2f;
    }

    /** 숨쉬기 — t초에서 hz회/초의 사인파(-1..1). */
    public static float breathe(double t, float hz) {
        return (float) Math.sin(t * Math.PI * 2.0 * Math.max(0.01f, hz));
    }

    /** 바운스 — 항상 0 이상(땅을 뚫지 않는다). */
    public static float bounce(double t, float hz, float amplitude, float phase) {
        float v = (float) Math.sin(t * Math.PI * 2.0 * hz + phase);
        return Math.max(0f, v) * amplitude;
    }

    /** 부르르 떨림 — 두 사인을 곱해 불규칙하게. -1..1 */
    public static float tremor(double t, float amount) {
        double x = Math.sin(t * 61.0) * Math.sin(t * 23.7 + 1.3);
        return (float) x * amount;
    }

    /**
     * 눈 깜빡임 값(0=감김, 1=뜸). rate 는 초당 대략 깜빡임 수 배율.
     * 주기 안에서 아주 짧게(6%)만 감는다.
     */
    public static float blinkOpenness(double t, float rate) {
        if (rate <= 0f) return 1f;
        double period = 3.6 / Math.max(0.05f, rate);
        double phase = (t % period) / period;
        if (phase > 0.94) {
            double k = (phase - 0.94) / 0.06; // 0..1
            return (float) Math.abs(Math.cos(k * Math.PI));
        }
        return 1f;
    }

    /** 배경 파동 반지름(0..1 진행) */
    public static float wavePhase(double t, float hz, int index, int count) {
        double p = (t * (0.10 + hz * 0.05) + index / (double) Math.max(1, count)) % 1.0;
        return (float) p;
    }

    public static int colorLerp(int a, int b, float t) {
        t = clamp(t, 0f, 1f);
        int ar = (a >> 16) & 0xFF, ag = (a >> 8) & 0xFF, ab = a & 0xFF;
        int br = (b >> 16) & 0xFF, bg = (b >> 8) & 0xFF, bb = b & 0xFF;
        int r = Math.round(lerp(ar, br, t));
        int g = Math.round(lerp(ag, bg, t));
        int bl = Math.round(lerp(ab, bb, t));
        return 0xFF000000 | (r << 16) | (g << 8) | bl;
    }

    public static int rgb(int[] c, int fallback) {
        if (c == null || c.length < 3) return fallback;
        int r = (int) clamp(c[0], 0, 255);
        int g = (int) clamp(c[1], 0, 255);
        int b = (int) clamp(c[2], 0, 255);
        return 0xFF000000 | (r << 16) | (g << 8) | b;
    }

    public static int withAlpha(int color, float alpha) {
        int a = Math.round(clamp(alpha, 0f, 1f) * 255f);
        return (color & 0x00FFFFFF) | (a << 24);
    }

    public static int lighten(int color, float t) {
        return colorLerp(color, 0xFFFFFFFF, t);
    }

    public static int darken(int color, float t) {
        return colorLerp(color, 0xFF202030, t);
    }

    /** 진행도 0..1 에서 위로 떠오르는 거리(0..-1) */
    public static float rise(float phase) {
        return -clamp(phase, 0f, 1f);
    }

    /** 진행도 0..1 의 페이드(0→1→0) */
    public static float fadeInOut(float phase) {
        float p = clamp(phase, 0f, 1f);
        return p < 0.15f ? p / 0.15f : (p > 0.7f ? (1f - p) / 0.3f : 1f);
    }
}
