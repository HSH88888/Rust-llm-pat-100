import com.hsh88888.rustpet.NativePet;

/**
 * PC JVM JNI 경계 시험 — 안드로이드에 올리기 전에, 같은 .so 를 실제 JDK 17 JVM 에
 * System.load() 해서 native 함수를 전부 호출한다. JNIEnv 함수 테이블 인덱스가
 * 틀리면 여기서 즉시 죽는다(그래서 이 시험이 곧 회귀 테스트다).
 */
public final class JniSmoke {
    private static int checks = 0;

    private static void ok(boolean condition, String what) {
        checks++;
        if (!condition) throw new AssertionError("실패: " + what);
        System.out.println("  OK  " + what);
    }

    private static void contains(String haystack, String needle, String what) {
        ok(haystack != null && haystack.contains(needle), what);
    }

    public static void main(String[] args) throws Exception {
        System.out.println("JNI 경계 시험 시작");
        ok(NativePet.load(), "librust_pet.so 로드");
        String dir = System.getProperty("java.io.tmpdir") + "/rustpet-jni-" + System.nanoTime();
        new java.io.File(dir).mkdirs();

        String version = NativePet.nativeVersion();
        System.out.println("version: " + version);
        contains(version, "\"ok\":true", "nativeVersion ok");
        contains(version, "\"states\":100", "100 상태 보고");
        contains(version, "\"params\":36596", "36,596 파라미터 보고");

        long h = NativePet.nativeOpen(dir);
        ok(h != 0, "nativeOpen 핸들");

        String hello = NativePet.nativeReact(h, "안녕");
        System.out.println("안녕 -> " + hello);
        contains(hello, "\"ok\":true", "한글 문자열 왕복");
        contains(hello, "\"emotion\":\"기쁨\"", "안녕 -> 기쁨");
        contains(hello, "\"face\":{", "표정 파라미터 포함");
        contains(hello, "\"motion\":{", "움직임 파라미터 포함");
        contains(hello, "\"inferNs\":", "추론 시간 보고");

        String sad = NativePet.nativeReact(h, "너무 슬프고 힘들어");
        contains(sad, "\"emotion\":\"위로\"", "슬픈 말 -> 위로");
        String sleepy = NativePet.nativeReact(h, "졸려 죽겠어...");
        contains(sleepy, "\"emotion\":\"졸림\"", "졸린 말 -> 졸림");
        String curious = NativePet.nativeReact(h, "이게 뭐야?");
        contains(curious, "\"emotion\":\"호기심\"", "물음 -> 호기심");

        String learned = NativePet.nativeLearn(h, "블루베리 파이 먹을래", 73);
        System.out.println("가르치기 -> " + learned);
        contains(learned, "\"state\":73", "가르친 상태가 즉시 최상위");
        contains(learned, "\"name\":\"삐짐·하트\"", "가르친 이름");
        contains(learned, "\"corrections\":1", "교정 횟수 증가");
        contains(learned, "\"learned\":true", "학습된 뇌 표시");

        String again = NativePet.nativeReact(h, "블루베리 파이 먹을래");
        contains(again, "\"state\":73", "다시 들어도 가르친 반응 유지");

        String praised = NativePet.nativePraise(h, "블루베리 파이 먹을래");
        contains(praised, "\"praise\":1", "칭찬 횟수 증가");

        String stats = NativePet.nativeStats(h);
        contains(stats, "\"learnSteps\":2", "학습 스텝 누적");
        contains(stats, "\"learned\":true", "통계에 학습 표시");

        ok(NativePet.nativeSave(h), "nativeSave");

        String states = NativePet.nativeStates();
        int n = states.split("\"face\":\\{", -1).length - 1;
        ok(n == 100, "상태 100개 직렬화 (실제 " + n + ")");
        contains(states, "\"name\":\"기쁨·반짝임\"", "상태 0 이름");
        contains(states, "\"name\":\"경계·빙글\"", "상태 99 이름");

        String one = NativePet.nativeState(57);
        contains(one, "\"name\":\"졸림·느린눈\"", "개별 상태 조회");
        ok("졸림·느린눈".equals(NativePet.nativeStateName(57)), "상태 이름 조회");

        String names = NativePet.nativeNames();
        ok(names.split("\"id\":", -1).length - 1 == 100, "이름 목록 100개");

        NativePet.nativeClose(h);
        ok(true, "nativeClose");

        // 새로 열면 디스크의 학습 파일을 복원한다.
        long h2 = NativePet.nativeOpen(dir);
        String restored = NativePet.nativeReact(h2, "블루베리 파이 먹을래");
        contains(restored, "\"state\":73", "저장된 학습 복원");
        String reset = NativePet.nativeReset(h2);
        contains(reset, "\"ok\":true", "nativeReset");
        String afterReset = NativePet.nativeReact(h2, "블루베리 파이 먹을래");
        ok(!afterReset.contains("\"state\":73"), "초기화 후 가르친 반응 사라짐");
        NativePet.nativeClose(h2);

        System.out.println("JNI 경계 시험 통과: " + checks + "개 확인");
    }
}
