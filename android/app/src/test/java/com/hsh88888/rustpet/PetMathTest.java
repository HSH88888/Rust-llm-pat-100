package com.hsh88888.rustpet;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertNotEquals;
import static org.junit.Assert.assertTrue;

import org.junit.Test;

public class PetMathTest {

    @Test
    public void clampKeepsValuesInRange() {
        assertEquals(0f, PetMath.clamp(-3f, 0f, 1f), 1e-6f);
        assertEquals(1f, PetMath.clamp(9f, 0f, 1f), 1e-6f);
        assertEquals(0.4f, PetMath.clamp(0.4f, 0f, 1f), 1e-6f);
    }

    @Test
    public void lerpInterpolates() {
        assertEquals(5f, PetMath.lerp(0f, 10f, 0.5f), 1e-6f);
        assertEquals(0f, PetMath.lerp(0f, 10f, -1f), 1e-6f);
        assertEquals(10f, PetMath.lerp(0f, 10f, 2f), 1e-6f);
    }

    @Test
    public void approachMovesTowardTargetWithoutOvershoot() {
        float v = 0f;
        for (int i = 0; i < 60; i++) {
            v = PetMath.approach(v, 1f, 8f, 1f / 60f);
            assertTrue(v >= 0f && v <= 1f);
        }
        assertTrue(v > 0.9f);
    }

    @Test
    public void approachIsStableWithZeroDelta() {
        assertEquals(0.3f, PetMath.approach(0.3f, 1f, 8f, 0f), 1e-6f);
    }

    @Test
    public void easeOutBackStartsAtZeroEndsAtOne() {
        assertEquals(0f, PetMath.easeOutBack(0f), 1e-5f);
        assertEquals(1f, PetMath.easeOutBack(1f), 1e-5f);
        assertTrue(PetMath.easeOutBack(0.7f) > 1f); // 살짝 지나침
    }

    @Test
    public void breatheIsBounded() {
        for (double t = 0; t < 5; t += 0.05) {
            float v = PetMath.breathe(t, 1.6f);
            assertTrue(v >= -1f && v <= 1f);
        }
    }

    @Test
    public void bounceNeverGoesBelowGround() {
        for (double t = 0; t < 4; t += 0.01) {
            assertTrue(PetMath.bounce(t, 1.2f, 0.8f, 0f) >= 0f);
        }
    }

    @Test
    public void tremorStaysWithinAmount() {
        for (double t = 0; t < 3; t += 0.01) {
            assertTrue(Math.abs(PetMath.tremor(t, 0.5f)) <= 0.5f + 1e-4f);
        }
    }

    @Test
    public void blinkClosesBriefly() {
        boolean closed = false;
        for (double t = 0; t < 6; t += 0.005) {
            float v = PetMath.blinkOpenness(t, 1f);
            assertTrue(v >= 0f && v <= 1f);
            if (v < 0.2f) closed = true;
        }
        assertTrue("눈이 한 번은 감겨야 한다", closed);
    }

    @Test
    public void blinkHonoursRate() {
        int closesSlow = 0;
        int closesFast = 0;
        for (double t = 0; t < 10; t += 0.002) {
            if (PetMath.blinkOpenness(t, 0.5f) < 0.2f) closesSlow++;
            if (PetMath.blinkOpenness(t, 2f) < 0.2f) closesFast++;
        }
        assertTrue(closesFast > closesSlow);
    }

    @Test
    public void wavePhaseWraps() {
        for (int i = 0; i < 4; i++) {
            float p = PetMath.wavePhase(3.3, 1.2f, i, 4);
            assertTrue(p >= 0f && p < 1f);
        }
    }

    @Test
    public void colorBlendHitsBothEnds() {
        int a = 0xFF102030;
        int b = 0xFFA0B0C0;
        assertEquals(a, PetMath.colorLerp(a, b, 0f));
        assertEquals(b, PetMath.colorLerp(a, b, 1f));
        int mid = PetMath.colorLerp(a, b, 0.5f);
        assertNotEquals(a, mid);
    }

    @Test
    public void rgbBuildsOpaqueColor() {
        int c = PetMath.rgb(new int[]{255, 196, 64}, 0);
        assertEquals(0xFFFFC440, c);
    }

    @Test
    public void alphaIsClamped() {
        int base = 0xFF112233;
        assertEquals(0x00112233, PetMath.withAlpha(base, -1f));
        assertEquals(0xFF112233, PetMath.withAlpha(base, 2f));
    }

    @Test
    public void fadeGoesUpAndDown() {
        assertEquals(0f, PetMath.fadeInOut(0f), 1e-5f);
        assertEquals(1f, PetMath.fadeInOut(0.4f), 1e-5f);
        assertEquals(0f, PetMath.fadeInOut(1f), 1e-5f);
    }

    @Test
    public void riseMovesUp() {
        assertEquals(0f, PetMath.rise(0f), 1e-6f);
        assertEquals(-1f, PetMath.rise(1f), 1e-6f);
    }
}
