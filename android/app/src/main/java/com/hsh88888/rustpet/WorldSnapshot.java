package com.hsh88888.rustpet;

import java.util.ArrayList;
import java.util.List;
import java.util.Map;

/** nativeWorld* 가 돌려준 월드 한 장면 — 10마리 + 최근 교류 로그 + 요약. */
public final class WorldSnapshot {
    public boolean ok;
    public String error = "";
    public long tick;
    public float clock;
    public int selected;
    public String summary = "";
    public final List<WorldPet> pets = new ArrayList<>();
    public final List<String> log = new ArrayList<>();
    /** 지금 벌어지고 있는 로봇 신호 대화들 */
    public final List<Talk> talk = new ArrayList<>();

    public static WorldSnapshot parse(String json) {
        WorldSnapshot w = new WorldSnapshot();
        Map<String, Object> m = MiniJson.asObject(MiniJson.parse(json));
        w.ok = MiniJson.bool(m.get("ok"), false);
        w.error = MiniJson.str(m.get("error"), "");
        if (!w.ok) return w;
        w.tick = MiniJson.i(m.get("tick"), 0);
        w.clock = MiniJson.f(m.get("clock"), 0f);
        w.selected = MiniJson.i(m.get("selected"), 0);
        w.summary = MiniJson.str(m.get("summary"), "");
        for (Object o : MiniJson.asArray(m.get("pets"))) {
            w.pets.add(WorldPet.parse(o));
        }
        for (Object o : MiniJson.asArray(m.get("log"))) {
            Map<String, Object> l = MiniJson.asObject(o);
            w.log.add(MiniJson.str(l.get("text"), ""));
        }
        for (Object o : MiniJson.asArray(m.get("talk"))) {
            w.talk.add(Talk.parse(o));
        }
        return w;
    }

    /** 이 펫이 끼어 있는 지금의 신호 대화(없으면 null). */
    public Talk talkOf(int petId) {
        for (Talk t : talk) {
            if (t.involves(petId)) return t;
        }
        return null;
    }

    public WorldPet pet(int index) {
        if (pets.isEmpty()) return null;
        return pets.get(Math.max(0, Math.min(pets.size() - 1, index)));
    }

    public String lastLog() {
        return log.isEmpty() ? "" : log.get(log.size() - 1);
    }
}
