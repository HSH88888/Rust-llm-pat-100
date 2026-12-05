package com.hsh88888.rustpet;

import java.util.Map;

/** 두 로봇이 주고받는 기계 신호 대화 한 장면(엔진 signals.rs 사전). */
public final class Talk {
    public long seq;
    public int fromId;
    public int toId;
    public String fromName = "";
    public String toName = "";
    /** 세계 사건: greet | comfort | spread_joy | friction */
    public String kind = "greet";
    /** 신호 종류: greet | comfort | joy | question | alert | sleepy | agree | bump */
    public String signalType = "greet";
    public String signalCode = "";
    public String signalGlyph = "";
    public String replyCode = "";
    public String replyGlyph = "";
    public float signalTone = 0.5f;
    public float replyTone = 0.5f;
    public String decoded = "";
    public int decodedEmotion = 0;
    public float age;
    public float span;
    public float progress;

    public static Talk parse(Object root) {
        Map<String, Object> m = MiniJson.asObject(root);
        Talk t = new Talk();
        t.seq = MiniJson.i(m.get("seq"), 0);
        t.fromId = MiniJson.i(m.get("fromId"), 0);
        t.toId = MiniJson.i(m.get("toId"), 0);
        t.fromName = MiniJson.str(m.get("fromName"), "");
        t.toName = MiniJson.str(m.get("toName"), "");
        t.kind = MiniJson.str(m.get("kind"), "greet");
        t.signalType = MiniJson.str(m.get("signalType"), "greet");
        t.signalCode = MiniJson.str(m.get("signalCode"), "");
        t.signalGlyph = MiniJson.str(m.get("signalGlyph"), "");
        t.replyCode = MiniJson.str(m.get("replyCode"), "");
        t.replyGlyph = MiniJson.str(m.get("replyGlyph"), "");
        t.signalTone = MiniJson.f(m.get("signalTone"), 0.5f);
        t.replyTone = MiniJson.f(m.get("replyTone"), 0.5f);
        t.decoded = MiniJson.str(m.get("decoded"), "");
        t.decodedEmotion = MiniJson.i(m.get("decodedEmotion"), 0);
        t.age = MiniJson.f(m.get("age"), 0f);
        t.span = MiniJson.f(m.get("span"), 4f);
        t.progress = MiniJson.f(m.get("progress"), 0f);
        return t;
    }

    public boolean involves(int petId) {
        return fromId == petId || toId == petId;
    }

    /** "모모 ♪ 삐-뽀♪ → 코코 뽀-삐" */
    public String line() {
        return fromName + " " + signalGlyph + " " + signalCode + "  →  "
                + toName + " " + replyGlyph + " " + replyCode;
    }
}
