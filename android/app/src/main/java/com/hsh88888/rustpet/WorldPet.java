package com.hsh88888.rustpet;

import java.util.List;
import java.util.Map;

/** 3D 월드에 사는 펫 한 마리 — 위치·성향·지금 표정·최근 교류. */
public final class WorldPet {
    public int id;
    public String name = "";
    public String personality = "";
    public String key = "";
    public int[] color = {255, 196, 140};
    public int[] accent = {255, 235, 200};
    public float x;
    public float y;
    public float z;
    public float yaw;
    public float energy = 0.5f;
    public float confidence;
    /** 이 로봇의 개인 보금자리(집 앞마당) 좌표와 '집에서 쉬는 중' 여부 */
    public float homeX;
    public float homeZ;
    public boolean atHome;
    public String friend = "";
    public float friendAffinity;
    public String hint = "";
    public PetState state = new PetState();

    // 화면 보간용(러스트 좌표로 부드럽게 따라간다)
    public float shownX;
    public float shownZ;
    public float shownYaw;

    public static WorldPet parse(Object root) {
        Map<String, Object> m = MiniJson.asObject(root);
        WorldPet p = new WorldPet();
        p.id = MiniJson.i(m.get("id"), 0);
        p.name = MiniJson.str(m.get("name"), "");
        p.personality = MiniJson.str(m.get("personality"), "");
        p.key = MiniJson.str(m.get("key"), "");
        p.color = rgb(m.get("color"), p.color);
        p.accent = rgb(m.get("accent"), p.accent);
        p.x = MiniJson.f(m.get("x"), 0f);
        p.y = MiniJson.f(m.get("y"), 0f);
        p.z = MiniJson.f(m.get("z"), 0f);
        p.yaw = MiniJson.f(m.get("yaw"), 0f);
        p.energy = MiniJson.f(m.get("energy"), 0.5f);
        p.homeX = MiniJson.f(m.get("homeX"), 0f);
        p.homeZ = MiniJson.f(m.get("homeZ"), 0f);
        p.atHome = MiniJson.bool(m.get("atHome"), false);
        p.confidence = MiniJson.f(m.get("confidence"), 0f);
        p.friend = MiniJson.str(m.get("friend"), "");
        p.friendAffinity = MiniJson.f(m.get("friendAffinity"), 0f);
        p.hint = MiniJson.str(m.get("hint"), "");
        p.state = PetState.parse(m.get("state"));
        p.shownX = p.x;
        p.shownZ = p.z;
        p.shownYaw = p.yaw;
        return p;
    }

    private static int[] rgb(Object o, int[] fallback) {
        List<Object> list = MiniJson.asArray(o);
        if (list.size() < 3) return fallback;
        return new int[]{
                MiniJson.i(list.get(0), fallback[0]),
                MiniJson.i(list.get(1), fallback[1]),
                MiniJson.i(list.get(2), fallback[2])
        };
    }

    /** 선택 정보 한 줄: "모모 · 다정형 · 위로·조금 · 단짝 코코" */
    public String describe() {
        String s = name + " · " + personality + " · " + state.name;
        if (atHome) {
            s += " · 보금자리에서 쉬는 중";
        }
        if (friend != null && !friend.isEmpty() && !friend.equals("-")) {
            s += " · 단짝 " + friend;
        }
        return s;
    }
}
