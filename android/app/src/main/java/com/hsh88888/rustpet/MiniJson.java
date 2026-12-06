package com.hsh88888.rustpet;

import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/**
 * 아주 작은 JSON 파서. 외부 라이브러리(org.json 은 단위 테스트에서 목이 됨) 없이
 * 러스트가 내려준 상태/반응 JSON 을 읽기 위해 직접 쓴다. 객체·배열·문자열·숫자·불리언만 다룬다.
 */
public final class MiniJson {
    private final String s;
    private int i;

    private MiniJson(String s) {
        this.s = s;
    }

    public static Object parse(String text) {
        if (text == null) return null;
        MiniJson p = new MiniJson(text);
        Object v = p.value();
        p.ws();
        if (p.i != text.length()) {
            throw new IllegalArgumentException("trailing characters at " + p.i);
        }
        return v;
    }

    @SuppressWarnings("unchecked")
    public static Map<String, Object> asObject(Object o) {
        return o instanceof Map ? (Map<String, Object>) o : new LinkedHashMap<>();
    }

    @SuppressWarnings("unchecked")
    public static List<Object> asArray(Object o) {
        return o instanceof List ? (List<Object>) o : new ArrayList<>();
    }

    public static String str(Object o, String fallback) {
        return o instanceof String ? (String) o : fallback;
    }

    public static double num(Object o, double fallback) {
        return o instanceof Number ? ((Number) o).doubleValue() : fallback;
    }

    public static float f(Object o, float fallback) {
        return o instanceof Number ? ((Number) o).floatValue() : fallback;
    }

    public static int i(Object o, int fallback) {
        return o instanceof Number ? (int) Math.round(((Number) o).doubleValue()) : fallback;
    }

    /** 금액처럼 큰 정수 — long 으로 읽는다. */
    public static long l(Object o, long fallback) {
        return o instanceof Number ? ((Number) o).longValue() : fallback;
    }

    public static boolean bool(Object o, boolean fallback) {
        return o instanceof Boolean ? (Boolean) o : fallback;
    }

    private Object value() {
        ws();
        if (i >= s.length()) throw new IllegalArgumentException("unexpected end");
        char c = s.charAt(i);
        switch (c) {
            case '{':
                return object();
            case '[':
                return array();
            case '"':
                return string();
            case 't':
                expect("true");
                return Boolean.TRUE;
            case 'f':
                expect("false");
                return Boolean.FALSE;
            case 'n':
                expect("null");
                return null;
            default:
                return number();
        }
    }

    private Map<String, Object> object() {
        Map<String, Object> m = new LinkedHashMap<>();
        i++; // {
        ws();
        if (peek() == '}') {
            i++;
            return m;
        }
        while (true) {
            ws();
            String key = string();
            ws();
            if (peek() != ':') throw new IllegalArgumentException("expected ':' at " + i);
            i++;
            m.put(key, value());
            ws();
            char c = peek();
            if (c == ',') {
                i++;
            } else if (c == '}') {
                i++;
                return m;
            } else {
                throw new IllegalArgumentException("expected ',' or '}' at " + i);
            }
        }
    }

    private List<Object> array() {
        List<Object> list = new ArrayList<>();
        i++; // [
        ws();
        if (peek() == ']') {
            i++;
            return list;
        }
        while (true) {
            list.add(value());
            ws();
            char c = peek();
            if (c == ',') {
                i++;
            } else if (c == ']') {
                i++;
                return list;
            } else {
                throw new IllegalArgumentException("expected ',' or ']' at " + i);
            }
        }
    }

    private String string() {
        if (peek() != '"') throw new IllegalArgumentException("expected string at " + i);
        i++;
        StringBuilder b = new StringBuilder();
        while (i < s.length()) {
            char c = s.charAt(i++);
            if (c == '"') return b.toString();
            if (c != '\\') {
                b.append(c);
                continue;
            }
            if (i >= s.length()) break;
            char e = s.charAt(i++);
            switch (e) {
                case '"': b.append('"'); break;
                case '\\': b.append('\\'); break;
                case '/': b.append('/'); break;
                case 'b': b.append('\b'); break;
                case 'f': b.append('\f'); break;
                case 'n': b.append('\n'); break;
                case 'r': b.append('\r'); break;
                case 't': b.append('\t'); break;
                case 'u':
                    if (i + 4 > s.length()) throw new IllegalArgumentException("bad \\u");
                    b.append((char) Integer.parseInt(s.substring(i, i + 4), 16));
                    i += 4;
                    break;
                default:
                    throw new IllegalArgumentException("bad escape \\" + e);
            }
        }
        throw new IllegalArgumentException("unterminated string");
    }

    private Number number() {
        int start = i;
        if (peek() == '-' || peek() == '+') i++;
        while (i < s.length() && "0123456789.eE+-".indexOf(s.charAt(i)) >= 0) i++;
        if (start == i) throw new IllegalArgumentException("bad number at " + start);
        String text = s.substring(start, i);
        try {
            if (text.indexOf('.') < 0 && text.indexOf('e') < 0 && text.indexOf('E') < 0) {
                long v = Long.parseLong(text);
                if (v >= Integer.MIN_VALUE && v <= Integer.MAX_VALUE) return (int) v;
                return v;
            }
            return Double.parseDouble(text);
        } catch (NumberFormatException ex) {
            throw new IllegalArgumentException("bad number: " + text);
        }
    }

    private void expect(String word) {
        if (!s.startsWith(word, i)) throw new IllegalArgumentException("expected " + word + " at " + i);
        i += word.length();
    }

    private char peek() {
        return i < s.length() ? s.charAt(i) : '\0';
    }

    void ws() {
        while (i < s.length() && Character.isWhitespace(s.charAt(i))) i++;
    }
}
