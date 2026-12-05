package com.hsh88888.rustpet;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertTrue;

import org.junit.Test;

public class WorldSnapshotTest {

    private static final String WORLD = "{\"ok\":true,\"version\":\"1.0.1\",\"tick\":12,"
            + "\"clock\":34.5,\"selected\":1,\"summary\":\"10마리 생활 중 · 가장 신난 펫: 루루\","
            + "\"pets\":["
            + "{\"id\":0,\"name\":\"모모\",\"personality\":\"다정형\",\"key\":\"caring\","
            + "\"color\":[255,172,196],\"accent\":[255,232,240],\"x\":0.5,\"y\":0.02,\"z\":-0.4,"
            + "\"yaw\":1.2,\"energy\":0.8,\"confidence\":0.55,\"friend\":\"코코\",\"friendAffinity\":0.62,"
            + "\"hint\":\"코코를 토닥여 줬어요\",\"state\":{\"id\":85,\"name\":\"위로·조금\","
            + "\"emotion\":\"위로\",\"variant\":\"조금\",\"color\":[255,176,132],"
            + "\"accent\":[255,225,200],\"bg\":[255,243,234],"
            + "\"face\":{\"eye\":\"closed\",\"eyeSize\":1.0,\"eyeTilt\":0,\"eyeGap\":1,"
            + "\"mouth\":\"smile\",\"mouthOpen\":0.2,\"mouthWidth\":1,\"cheek\":\"blush\","
            + "\"effect\":\"heart\",\"effectCount\":2,\"ear\":\"droop\",\"earAngle\":16,"
            + "\"tail\":\"curl\",\"tailWag\":0.3,\"paw\":0.15},"
            + "\"motion\":{\"bounce\":0.1,\"tremor\":0,\"breathHz\":0.65,\"ripple\":0.35,"
            + "\"tilt\":0,\"spin\":0,\"blinkRate\":0.35}}},"
            + "{\"id\":1,\"name\":\"루루\",\"personality\":\"활발형\",\"key\":\"lively\","
            + "\"color\":[255,168,88],\"accent\":[255,226,170],\"x\":-0.7,\"y\":0.05,\"z\":0.3,"
            + "\"yaw\":-2.1,\"energy\":0.6,\"confidence\":0.7,\"friend\":\"모모\",\"friendAffinity\":0.4,"
            + "\"hint\":\"루루는 신남·많이예요\",\"state\":{\"id\":30,\"name\":\"신남·많이\","
            + "\"emotion\":\"신남\",\"variant\":\"많이\",\"color\":[198,226,88],"
            + "\"accent\":[242,251,188],\"bg\":[247,252,230],"
            + "\"face\":{\"eye\":\"wide\",\"eyeSize\":1.4,\"eyeTilt\":0,\"eyeGap\":1.05,"
            + "\"mouth\":\"grin\",\"mouthOpen\":0.7,\"mouthWidth\":1.1,\"cheek\":\"blush\","
            + "\"effect\":\"note\",\"effectCount\":4,\"ear\":\"twitch\",\"earAngle\":34,"
            + "\"tail\":\"wag\",\"tailWag\":0.9,\"paw\":0.8},"
            + "\"motion\":{\"bounce\":0.75,\"tremor\":0.05,\"breathHz\":2.0,\"ripple\":0.6,"
            + "\"tilt\":0,\"spin\":0,\"blinkRate\":1.6}}}],"
            + "\"log\":[{\"tick\":12,\"a\":0,\"b\":2,\"text\":\"모모가 코코를 토닥여 줬어요\"}],"
            + "\"paramCount\":64248}";

    @Test
    public void parsesTenPetWorldShape() {
        WorldSnapshot w = WorldSnapshot.parse(WORLD);
        assertTrue(w.ok);
        assertEquals(12, w.tick);
        assertEquals(34.5f, w.clock, 1e-4f);
        assertEquals(1, w.selected);
        assertEquals(2, w.pets.size());
        assertEquals("10마리 생활 중 · 가장 신난 펫: 루루", w.summary);
        assertEquals("모모가 코코를 토닥여 줬어요", w.lastLog());
    }

    @Test
    public void parsesPetPositionAndPersonality() {
        WorldSnapshot w = WorldSnapshot.parse(WORLD);
        WorldPet p = w.pet(0);
        assertEquals("모모", p.name);
        assertEquals("다정형", p.personality);
        assertEquals("caring", p.key);
        assertEquals(0.5f, p.x, 1e-5f);
        assertEquals(-0.4f, p.z, 1e-5f);
        assertEquals(0.8f, p.energy, 1e-5f);
        assertEquals("코코", p.friend);
        assertEquals(0.62f, p.friendAffinity, 1e-5f);
        assertEquals(p.x, p.shownX, 1e-5f);
    }

    @Test
    public void parsesStateWithAnimalParts() {
        WorldSnapshot w = WorldSnapshot.parse(WORLD);
        PetState s = w.pet(0).state;
        assertEquals(85, s.id);
        assertEquals("위로·조금", s.name);
        assertEquals("closed", s.eye);
        assertEquals("droop", s.ear);
        assertEquals(16f, s.earAngle, 1e-5f);
        assertEquals("curl", s.tail);
        assertEquals(0.3f, s.tailWag, 1e-5f);
        assertEquals(0.15f, s.paw, 1e-5f);
        assertEquals(255, s.color[0]);
        assertEquals(226, w.pet(1).accent[1]);
    }

    @Test
    public void describeShowsNamePersonalityStateAndFriend() {
        WorldSnapshot w = WorldSnapshot.parse(WORLD);
        assertEquals("모모 · 다정형 · 위로·조금 · 단짝 코코", w.pet(0).describe());
    }

    @Test
    public void parsesHomeAndRestingState() {
        WorldSnapshot w = WorldSnapshot.parse("{\"ok\":true,\"pets\":[{\"id\":9,\"name\":\"포포\","
                + "\"homeX\":-2.44,\"homeZ\":7.51,\"atHome\":true}]}");
        WorldPet p = w.pet(0);
        assertEquals(-2.44f, p.homeX, 1e-4f);
        assertEquals(7.51f, p.homeZ, 1e-4f);
        assertTrue(p.atHome);
        assertTrue(p.describe().contains("보금자리에서 쉬는 중"));
        WorldSnapshot idle = WorldSnapshot.parse("{\"ok\":true,\"pets\":[{\"id\":0}]}");
        assertFalse(idle.pet(0).atHome);
        assertFalse(idle.pet(0).describe().contains("보금자리"));
    }

    @Test
    public void errorJsonIsNotOk() {
        WorldSnapshot w = WorldSnapshot.parse("{\"ok\":false,\"error\":\"pet not open\"}");
        assertFalse(w.ok);
        assertEquals("pet not open", w.error);
        assertTrue(w.pets.isEmpty());
    }

    @Test
    public void missingPetFieldsFallBack() {
        WorldSnapshot w = WorldSnapshot.parse("{\"ok\":true,\"tick\":1,\"pets\":[{\"id\":3}]}");
        assertEquals(1, w.pets.size());
        WorldPet p = w.pet(0);
        assertEquals(3, p.id);
        assertEquals("", p.name);
        assertEquals(0.5f, p.energy, 1e-5f);
        assertEquals("smile", p.state.mouth);
        assertEquals("perk", p.state.ear);
    }
}
