package com.hsh88888.rustpet;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertTrue;

import org.junit.Test;

import java.util.List;

public class ReactionTest {

    private static final String REACTION = "{"
            + "\"ok\":true,\"version\":\"1.0.0\",\"state\":73,\"id\":73,"
            + "\"name\":\"삐짐·하트\",\"emotion\":\"삐짐\",\"variant\":\"하트\","
            + "\"confidence\":0.62,\"emotionConfidence\":0.81,"
            + "\"color\":[232,104,116],\"accent\":[255,190,190],\"bg\":[255,232,232],"
            + "\"face\":{\"eye\":\"cross\",\"eyeSize\":1.1,\"eyeTilt\":-8,\"eyeGap\":1,"
            + "\"mouth\":\"pout\",\"mouthOpen\":0.3,\"mouthWidth\":1,\"cheek\":\"anger\","
            + "\"effect\":\"heart\",\"effectCount\":4},"
            + "\"motion\":{\"bounce\":0.2,\"tremor\":0.3,\"breathHz\":1.4,\"ripple\":0.5,"
            + "\"tilt\":-7,\"spin\":0,\"blinkRate\":0.7},"
            + "\"top\":[{\"id\":73,\"name\":\"삐짐·하트\",\"p\":0.62},"
            + "{\"id\":72,\"name\":\"삐짐·고개갸웃\",\"p\":0.1}],"
            + "\"mood\":80,\"moodName\":\"위로·반짝임\",\"learnSteps\":5,\"corrections\":2,"
            + "\"praise\":3,\"learned\":true,\"inferNs\":21000,\"paramCount\":36596}";

    @Test
    public void parsesAReaction() {
        Reaction r = Reaction.parse(REACTION);
        assertTrue(r.ok);
        assertEquals(73, r.state.id);
        assertEquals("삐짐·하트", r.state.name);
        assertEquals("삐짐", r.state.emotion);
        assertEquals("하트", r.state.variant);
        assertEquals(0.62f, r.confidence, 1e-5f);
        assertEquals(0.81f, r.emotionConfidence, 1e-5f);
        assertEquals(0.021f, r.inferMs(), 1e-4f);
        assertEquals(5, r.learnSteps);
        assertEquals(2, r.corrections);
        assertEquals(3, r.praise);
        assertTrue(r.learned);
        assertEquals("위로·반짝임", r.moodName);
    }

    @Test
    public void parsesFaceAndMotion() {
        Reaction r = Reaction.parse(REACTION);
        assertEquals("cross", r.state.eye);
        assertEquals(1.1f, r.state.eyeSize, 1e-5f);
        assertEquals(-8f, r.state.eyeTilt, 1e-5f);
        assertEquals("pout", r.state.mouth);
        assertEquals("anger", r.state.cheek);
        assertEquals("heart", r.state.effect);
        assertEquals(4, r.state.effectCount);
        assertEquals(1.4f, r.state.breathHz, 1e-5f);
        assertEquals(0.7f, r.state.blinkRate, 1e-5f);
        assertEquals(232, r.state.color[0]);
        assertEquals(190, r.state.accent[1]);
    }

    @Test
    public void parsesTopList() {
        Reaction r = Reaction.parse(REACTION);
        assertEquals(2, r.topNames.size());
        assertEquals("삐짐·하트", r.topNames.get(0));
        assertEquals(0.1f, r.topProbs.get(1), 1e-5f);
    }

    @Test
    public void headlineShowsEmotionConfidence() {
        Reaction r = Reaction.parse(REACTION);
        assertEquals("삐짐·하트  81%", r.headline());
    }

    @Test
    public void errorJsonIsNotOk() {
        Reaction r = Reaction.parse("{\"ok\":false,\"error\":\"pet not open\"}");
        assertFalse(r.ok);
        assertEquals("pet not open", r.error);
    }

    @Test
    public void missingFieldsFallBackSafely() {
        PetState s = PetState.parse(MiniJson.parse("{}"));
        assertEquals(0, s.id);
        assertEquals("round", s.eye);
        assertEquals(1f, s.eyeSize, 1e-5f);
        assertEquals("smile", s.mouth);
        assertEquals(1f, s.breathHz, 1e-5f);
    }

    @Test
    public void stateListParses() {
        String json = "[{\"id\":0,\"name\":\"기쁨·반짝임\"},{\"id\":99,\"name\":\"경계·빙글\"}]";
        List<Object> list = PetState.parseList(json);
        assertEquals(2, list.size());
        assertEquals(99, PetState.parse(list.get(1)).id);
    }

    @Test
    public void copyIsIndependent() {
        PetState a = PetState.parse(MiniJson.parse("{\"id\":5,\"color\":[1,2,3]}"));
        PetState b = a.copy();
        b.color[0] = 99;
        assertEquals(1, a.color[0]);
        assertEquals(99, b.color[0]);
    }
}
