package com.hsh88888.rustpet;

import java.util.List;
import java.util.Map;

/** 러스트가 내려준 120개 상태 중 하나의 완전한 표정·귀/꼬리·움직임 파라미터. */
public final class PetState {
    public int id;
    public String name = "";
    public String emotion = "";
    public String variant = "";
    public int[] color = {255, 196, 64};
    public int[] accent = {255, 236, 150};
    public int[] bg = {255, 247, 222};

    // 표정
    public String eye = "round";
    public float eyeSize = 1f;
    public float eyeTilt = 0f;
    public float eyeGap = 1f;
    public String mouth = "smile";
    public float mouthOpen = 0.2f;
    public float mouthWidth = 1f;
    public String cheek = "none";
    public String effect = "none";
    public int effectCount = 0;
    public String ear = "perk";
    public float earAngle = 22f;
    public String tail = "wag";
    public float tailWag = 0.5f;
    public float paw = 0.2f;

    // 움직임
    public float bounce = 0.1f;
    public float tremor = 0f;
    public float breathHz = 1f;
    public float ripple = 0.2f;
    public float tilt = 0f;
    public float spin = 0f;
    public float blinkRate = 1f;

    public static PetState parse(Object root) {
        Map<String, Object> m = MiniJson.asObject(root);
        PetState st = new PetState();
        st.id = MiniJson.i(m.containsKey("id") ? m.get("id") : m.get("state"), 0);
        st.name = MiniJson.str(m.get("name"), "");
        st.emotion = MiniJson.str(m.get("emotion"), "");
        st.variant = MiniJson.str(m.get("variant"), "");
        st.color = rgbArray(m.get("color"), st.color);
        st.accent = rgbArray(m.get("accent"), st.accent);
        st.bg = rgbArray(m.get("bg"), st.bg);

        Map<String, Object> face = MiniJson.asObject(m.get("face"));
        st.eye = MiniJson.str(face.get("eye"), st.eye);
        st.eyeSize = MiniJson.f(face.get("eyeSize"), st.eyeSize);
        st.eyeTilt = MiniJson.f(face.get("eyeTilt"), st.eyeTilt);
        st.eyeGap = MiniJson.f(face.get("eyeGap"), st.eyeGap);
        st.mouth = MiniJson.str(face.get("mouth"), st.mouth);
        st.mouthOpen = MiniJson.f(face.get("mouthOpen"), st.mouthOpen);
        st.mouthWidth = MiniJson.f(face.get("mouthWidth"), st.mouthWidth);
        st.cheek = MiniJson.str(face.get("cheek"), st.cheek);
        st.effect = MiniJson.str(face.get("effect"), st.effect);
        st.effectCount = MiniJson.i(face.get("effectCount"), st.effectCount);
        st.ear = MiniJson.str(face.get("ear"), st.ear);
        st.earAngle = MiniJson.f(face.get("earAngle"), st.earAngle);
        st.tail = MiniJson.str(face.get("tail"), st.tail);
        st.tailWag = MiniJson.f(face.get("tailWag"), st.tailWag);
        st.paw = MiniJson.f(face.get("paw"), st.paw);

        Map<String, Object> motion = MiniJson.asObject(m.get("motion"));
        st.bounce = MiniJson.f(motion.get("bounce"), st.bounce);
        st.tremor = MiniJson.f(motion.get("tremor"), st.tremor);
        st.breathHz = MiniJson.f(motion.get("breathHz"), st.breathHz);
        st.ripple = MiniJson.f(motion.get("ripple"), st.ripple);
        st.tilt = MiniJson.f(motion.get("tilt"), st.tilt);
        st.spin = MiniJson.f(motion.get("spin"), st.spin);
        st.blinkRate = MiniJson.f(motion.get("blinkRate"), st.blinkRate);
        return st;
    }

    public static PetState fromJson(String json) {
        return parse(MiniJson.parse(json));
    }

    public static List<Object> parseList(String json) {
        return MiniJson.asArray(MiniJson.parse(json));
    }

    private static int[] rgbArray(Object o, int[] fallback) {
        List<Object> list = MiniJson.asArray(o);
        if (list.size() < 3) return fallback;
        return new int[]{
                MiniJson.i(list.get(0), fallback[0]),
                MiniJson.i(list.get(1), fallback[1]),
                MiniJson.i(list.get(2), fallback[2])
        };
    }

    /** 보간용 복사본 */
    public PetState copy() {
        PetState s = new PetState();
        s.id = id;
        s.name = name;
        s.emotion = emotion;
        s.variant = variant;
        s.color = color.clone();
        s.accent = accent.clone();
        s.bg = bg.clone();
        s.eye = eye;
        s.eyeSize = eyeSize;
        s.eyeTilt = eyeTilt;
        s.eyeGap = eyeGap;
        s.mouth = mouth;
        s.mouthOpen = mouthOpen;
        s.mouthWidth = mouthWidth;
        s.cheek = cheek;
        s.effect = effect;
        s.effectCount = effectCount;
        s.ear = ear;
        s.earAngle = earAngle;
        s.tail = tail;
        s.tailWag = tailWag;
        s.paw = paw;
        s.bounce = bounce;
        s.tremor = tremor;
        s.breathHz = breathHz;
        s.ripple = ripple;
        s.tilt = tilt;
        s.spin = spin;
        s.blinkRate = blinkRate;
        return s;
    }
}
