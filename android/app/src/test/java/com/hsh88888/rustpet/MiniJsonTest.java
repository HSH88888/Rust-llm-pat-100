package com.hsh88888.rustpet;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertTrue;
import static org.junit.Assert.fail;

import org.junit.Test;

import java.util.List;
import java.util.Map;

public class MiniJsonTest {

    @Test
    public void parsesKoreansAndNumbers() {
        Map<String, Object> m = MiniJson.asObject(MiniJson.parse(
                "{\"name\":\"기쁨·반짝임\",\"id\":0,\"p\":0.875,\"ok\":true}"));
        assertEquals("기쁨·반짝임", MiniJson.str(m.get("name"), ""));
        assertEquals(0, MiniJson.i(m.get("id"), -1));
        assertEquals(0.875f, MiniJson.f(m.get("p"), 0f), 1e-6f);
        assertTrue(MiniJson.bool(m.get("ok"), false));
    }

    @Test
    public void parsesNestedArrays() {
        Object root = MiniJson.parse("{\"top\":[{\"id\":1,\"name\":\"설렘\"},{\"id\":2}]}");
        List<Object> top = MiniJson.asArray(MiniJson.asObject(root).get("top"));
        assertEquals(2, top.size());
        assertEquals("설렘", MiniJson.str(MiniJson.asObject(top.get(0)).get("name"), ""));
        assertEquals(2, MiniJson.i(MiniJson.asObject(top.get(1)).get("id"), 0));
    }

    @Test
    public void parsesEscapes() {
        Map<String, Object> m = MiniJson.asObject(MiniJson.parse(
                "{\"a\":\"줄\\n바꿈\",\"b\":\"따옴\\\"표\",\"c\":\"\\uD55C\\uAE00\"}"));
        assertEquals("줄\n바꿈", m.get("a"));
        assertEquals("따옴\"표", m.get("b"));
        assertEquals("한글", m.get("c"));
    }

    @Test
    public void parsesNegativeAndExponentNumbers() {
        Map<String, Object> m = MiniJson.asObject(MiniJson.parse("{\"a\":-12,\"b\":1.5e3}"));
        assertEquals(-12, MiniJson.i(m.get("a"), 0));
        assertEquals(1500f, MiniJson.f(m.get("b"), 0f), 1e-3f);
    }

    @Test
    public void parsesNullAndFalse() {
        Map<String, Object> m = MiniJson.asObject(MiniJson.parse("{\"a\":null,\"b\":false}"));
        assertFalse(MiniJson.bool(m.get("b"), true));
        assertEquals("기본", MiniJson.str(m.get("a"), "기본"));
    }

    @Test
    public void emptyObjectAndArray() {
        assertTrue(MiniJson.asObject(MiniJson.parse("{}")).isEmpty());
        assertTrue(MiniJson.asArray(MiniJson.parse("[]")).isEmpty());
    }

    @Test
    public void rejectsBrokenJson() {
        for (String bad : new String[]{"{", "{\"a\":}", "[1,]", "nope", "{\"a\":1} x", "\"abc"}) {
            try {
                MiniJson.parse(bad);
                fail("should reject: " + bad);
            } catch (RuntimeException expected) {
                // ok
            }
        }
    }

    @Test
    public void helpersReturnFallbacksForWrongTypes() {
        assertEquals(7, MiniJson.i("문자", 7));
        assertEquals("x", MiniJson.str(42, "x"));
        assertTrue(MiniJson.asObject(null).isEmpty());
        assertTrue(MiniJson.asArray("nope").isEmpty());
    }
}
