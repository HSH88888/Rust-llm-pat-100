package com.hsh88888.rustpet;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertNull;
import static org.junit.Assert.assertTrue;

import org.junit.Test;

public class TalkTest {

    private static final String WORLD = "{\"ok\":true,\"version\":\"1.1.0\",\"tick\":12,"
            + "\"clock\":34.5,\"selected\":0,\"summary\":\"10마리 생활 중\",\"pets\":[],\"log\":[],"
            + "\"talk\":[{\"seq\":7,\"fromId\":0,\"toId\":2,\"fromName\":\"모모\",\"toName\":\"코코\","
            + "\"kind\":\"comfort\",\"signalType\":\"comfort\",\"decoded\":\"위로\",\"decodedEmotion\":21,"
            + "\"signalCode\":\"둥실~\",\"signalGlyph\":\"♥\",\"signalTone\":0.62,"
            + "\"signalRhythm\":\"길게-부드럽게\",\"signalPattern\":[[0.9,0.16],[1.0,0.1],[1.12,0.12],[1.12,0.2]],"
            + "\"replyType\":\"agree\",\"replyCode\":\"뽀-삐\",\"replyGlyph\":\"~\",\"replyTone\":0.55,"
            + "\"replyRhythm\":\"짧게-길게\",\"replyPattern\":[[1.15,0.07],[1.15,0.06],[0.95,0.07],[0.95,0.16]],"
            + "\"age\":1.2,\"span\":4.32,\"progress\":0.2778}],\"paramCount\":64248}";

    @Test
    public void parsesRunningSignalTalk() {
        WorldSnapshot w = WorldSnapshot.parse(WORLD);
        assertTrue(w.ok);
        assertEquals(1, w.talk.size());
        Talk t = w.talk.get(0);
        assertEquals(7, t.seq);
        assertEquals(0, t.fromId);
        assertEquals(2, t.toId);
        assertEquals("모모", t.fromName);
        assertEquals("코코", t.toName);
        assertEquals("comfort", t.signalType);
        assertEquals("둥실~", t.signalCode);
        assertEquals("♥", t.signalGlyph);
        assertEquals("뽀-삐", t.replyCode);
        assertEquals(21, t.decodedEmotion);
        assertEquals(0.62f, t.signalTone, 1e-4f);
        assertEquals(4.32f, t.span, 1e-4f);
        assertEquals(0.2778f, t.progress, 1e-4f);
    }

    @Test
    public void talkOfFindsEitherSideAndLineIsReadable() {
        WorldSnapshot w = WorldSnapshot.parse(WORLD);
        assertEquals("모모 ♥ 둥실~  →  코코 ~ 뽀-삐", w.talkOf(0).line());
        assertTrue(w.talkOf(2) != null);
        assertNull(w.talkOf(5));
    }

    @Test
    public void worldWithoutTalkParsesToEmptyList() {
        WorldSnapshot w = WorldSnapshot.parse(
                "{\"ok\":true,\"tick\":1,\"pets\":[],\"log\":[]}");
        assertTrue(w.talk.isEmpty());
        assertNull(w.talkOf(0));
    }
}
