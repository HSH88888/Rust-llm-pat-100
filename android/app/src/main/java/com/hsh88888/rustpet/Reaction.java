package com.hsh88888.rustpet;

import java.util.ArrayList;
import java.util.List;
import java.util.Map;

/** nativeReact/nativeLearn 등이 돌려준 한 번의 반응. */
public final class Reaction {
    public boolean ok;
    public String error = "";
    public PetState state = new PetState();
    public float confidence;
    public float emotionConfidence;
    public String moodName = "";
    public int learnSteps;
    public int corrections;
    public int praise;
    public boolean learned;
    public long inferNs;
    public String version = "";
    public final List<String> topNames = new ArrayList<>();
    public final List<Float> topProbs = new ArrayList<>();

    public static Reaction parse(String json) {
        Reaction r = new Reaction();
        Map<String, Object> m = MiniJson.asObject(MiniJson.parse(json));
        r.ok = MiniJson.bool(m.get("ok"), false);
        r.error = MiniJson.str(m.get("error"), "");
        if (!r.ok) return r;
        r.state = PetState.parse(m);
        r.confidence = MiniJson.f(m.get("confidence"), 0f);
        r.emotionConfidence = MiniJson.f(m.get("emotionConfidence"), r.confidence);
        r.moodName = MiniJson.str(m.get("moodName"), "");
        r.learnSteps = MiniJson.i(m.get("learnSteps"), 0);
        r.corrections = MiniJson.i(m.get("corrections"), 0);
        r.praise = MiniJson.i(m.get("praise"), 0);
        r.learned = MiniJson.bool(m.get("learned"), false);
        r.inferNs = MiniJson.i(m.get("inferNs"), 0);
        r.version = MiniJson.str(m.get("version"), "");
        for (Object o : MiniJson.asArray(m.get("top"))) {
            Map<String, Object> t = MiniJson.asObject(o);
            r.topNames.add(MiniJson.str(t.get("name"), "?"));
            r.topProbs.add(MiniJson.f(t.get("p"), 0f));
        }
        return r;
    }

    public float inferMs() {
        return inferNs / 1_000_000f;
    }

    /** 화면 아래에 띄울 한 줄: "기쁨·반짝임 87%" */
    public String headline() {
        int pct = Math.round(emotionConfidence * 100f);
        return state.name + "  " + pct + "%";
    }
}
