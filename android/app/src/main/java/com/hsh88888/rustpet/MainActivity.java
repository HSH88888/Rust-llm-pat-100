package com.hsh88888.rustpet;

import android.Manifest;
import android.app.AlertDialog;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.graphics.Color;
import android.os.Build;
import android.os.Bundle;
import android.os.SystemClock;
import android.speech.RecognitionListener;
import android.speech.RecognizerIntent;
import android.speech.SpeechRecognizer;
import android.text.InputType;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowInsets;
import android.widget.ArrayAdapter;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.Spinner;
import android.widget.TextView;
import android.widget.Toast;

import java.util.ArrayList;
import java.util.List;
import java.util.Locale;


/**
 * 펫 화면 — 원형/사각형 디스플레이, 60fps 캔버스, 한국어 귀(음성+텍스트),
 * 즉각 가르치기(감정×변주 선택)까지.
 */
public class MainActivity extends android.app.Activity implements RecognitionListener {
    private static final int REQ_AUDIO = 401;
    private static final int BG = 0xFFFFF8F0;

    private long handle;
    private PetView petView;
    private TextView titleText;
    private TextView engineText;
    private TextView reactionText;
    private TextView detailText;
    private TextView statusText;
    private EditText input;
    private Button micButton;
    private Button shapeButton;

    private final List<PetState> states = new ArrayList<>();
    private String lastText = null;
    private SpeechRecognizer recognizer;
    private boolean listening = false;
    private long lastPartialAt = 0L;

    private int pad;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        pad = dp(16);
        getWindow().setStatusBarColor(BG);
        getWindow().setNavigationBarColor(BG);
        getWindow().getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR);
        setContentView(buildUi());

        if (!NativePet.load()) {
            status("엔진을 불러오지 못했어요: " + NativePet.loadError());
            shapeButton.setEnabled(false);
            micButton.setEnabled(false);
            return;
        }
        handle = NativePet.nativeOpen(getFilesDir().getAbsolutePath());
        if (handle == 0) {
            status("펫을 열지 못했어요.");
            return;
        }
        loadStates();
        apply(Reaction.parse(NativePet.nativeInitial(handle)));
        status("말을 걸어 보세요. 펫은 말하지 않고 표정으로 답해요.");
    }

    // ------------------------------------------------------------ 화면 구성

    private int dp(int v) {
        return Math.round(v * getResources().getDisplayMetrics().density);
    }

    private View buildUi() {
        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setBackgroundColor(BG);
        root.setPadding(pad, pad, pad, pad);
        root.setOnApplyWindowInsetsListener((v, insets) -> {
            int top;
            int bottom;
            if (Build.VERSION.SDK_INT >= 30) {
                android.graphics.Insets bars = insets.getInsets(
                        WindowInsets.Type.systemBars() | WindowInsets.Type.ime());
                top = bars.top;
                bottom = bars.bottom;
            } else {
                top = insets.getSystemWindowInsetTop();
                bottom = insets.getSystemWindowInsetBottom();
            }
            v.setPadding(pad, pad + top, pad, pad + bottom);
            return insets;
        });

        // 헤더
        LinearLayout header = new LinearLayout(this);
        header.setOrientation(LinearLayout.HORIZONTAL);
        header.setGravity(Gravity.CENTER_VERTICAL);

        LinearLayout titles = new LinearLayout(this);
        titles.setOrientation(LinearLayout.VERTICAL);
        titleText = new TextView(this);
        titleText.setText("🐾 러스트 펫 100");
        titleText.setTextSize(21f);
        titleText.setTextColor(0xFF2E2634);
        titleText.setTypeface(android.graphics.Typeface.DEFAULT_BOLD);
        engineText = new TextView(this);
        engineText.setTextSize(11f);
        engineText.setTextColor(0xFF8C8496);
        titles.addView(titleText);
        titles.addView(engineText);
        header.addView(titles, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        shapeButton = new Button(this);
        shapeButton.setText("사각형");
        shapeButton.setAllCaps(false);
        shapeButton.setTextSize(12f);
        shapeButton.setOnClickListener(v -> toggleShape());
        header.addView(shapeButton);
        root.addView(header);

        // 디스플레이
        petView = new PetView(this);
        LinearLayout.LayoutParams petLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f);
        petLp.topMargin = dp(8);
        root.addView(petView, petLp);

        reactionText = new TextView(this);
        reactionText.setTextSize(18f);
        reactionText.setTextColor(0xFF2E2634);
        reactionText.setGravity(Gravity.CENTER);
        reactionText.setTypeface(android.graphics.Typeface.DEFAULT_BOLD);
        reactionText.setText("…");
        LinearLayout.LayoutParams rlp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        rlp.topMargin = dp(10);
        root.addView(reactionText, rlp);

        detailText = new TextView(this);
        detailText.setTextSize(11f);
        detailText.setTextColor(0xFF8C8496);
        detailText.setGravity(Gravity.CENTER);
        root.addView(detailText);

        // 가르치기 / 칭찬 / 초기화
        LinearLayout teachRow = new LinearLayout(this);
        teachRow.setOrientation(LinearLayout.HORIZONTAL);
        LinearLayout.LayoutParams trlp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        trlp.topMargin = dp(8);
        root.addView(teachRow, trlp);

        Button teachButton = new Button(this);
        teachButton.setText("다른 반응 가르치기");
        teachButton.setAllCaps(false);
        teachButton.setTextSize(12f);
        teachButton.setOnClickListener(v -> showTeachDialog());
        teachRow.addView(teachButton, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1.4f));

        Button praiseButton = new Button(this);
        praiseButton.setText("칭찬");
        praiseButton.setAllCaps(false);
        praiseButton.setTextSize(12f);
        praiseButton.setOnClickListener(v -> praise());
        teachRow.addView(praiseButton, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 0.6f));

        Button resetButton = new Button(this);
        resetButton.setText("초기화");
        resetButton.setAllCaps(false);
        resetButton.setTextSize(12f);
        resetButton.setOnClickListener(v -> confirmReset());
        teachRow.addView(resetButton, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 0.7f));

        // 입력
        LinearLayout inputRow = new LinearLayout(this);
        inputRow.setOrientation(LinearLayout.HORIZONTAL);
        inputRow.setGravity(Gravity.CENTER_VERTICAL);
        LinearLayout.LayoutParams irlp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        irlp.topMargin = dp(6);
        root.addView(inputRow, irlp);

        input = new EditText(this);
        input.setHint("펫에게 말해 보세요");
        input.setTextSize(15f);
        input.setSingleLine(true);
        input.setInputType(InputType.TYPE_CLASS_TEXT);
        inputRow.addView(input, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));

        Button send = new Button(this);
        send.setText("보내기");
        send.setAllCaps(false);
        send.setTextSize(13f);
        send.setOnClickListener(v -> sendText());
        inputRow.addView(send);

        // 귀
        micButton = new Button(this);
        micButton.setText("🎤  말하기");
        micButton.setAllCaps(false);
        micButton.setTextSize(19f);
        LinearLayout.LayoutParams mlp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, dp(60));
        mlp.topMargin = dp(6);
        root.addView(micButton, mlp);
        micButton.setOnClickListener(v -> startListening());

        statusText = new TextView(this);
        statusText.setTextSize(11f);
        statusText.setTextColor(0xFF8C8496);
        statusText.setGravity(Gravity.CENTER);
        statusText.setText(" ");
        LinearLayout.LayoutParams slp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        slp.topMargin = dp(4);
        root.addView(statusText, slp);

        return root;
    }

    private void loadStates() {
        states.clear();
        try {
            String json = NativePet.nativeStates();
            for (Object o : PetState.parseList(json)) {
                PetState s = PetState.parse(o);
                states.add(s);
            }
            String ver = NativePet.nativeVersion();
            Object v = MiniJson.parse(ver);
            int count = MiniJson.i(MiniJson.asObject(v).get("states"), states.size());
            int params = MiniJson.i(MiniJson.asObject(v).get("params"), 0);
            String version = MiniJson.str(MiniJson.asObject(v).get("version"), "1.0.0");
            engineText.setText(String.format(Locale.KOREA,
                    "100상태 엔진 v%s · %d개 상태 · 파라미터 %,d", version, count, params));
        } catch (RuntimeException e) {
            engineText.setText("상태 목록을 읽지 못했어요");
        }
    }

    private void toggleShape() {
        boolean next = !petView.isCircle();
        petView.setShape(next);
        shapeButton.setText(next ? "사각형" : "원형");
    }

    // ------------------------------------------------------------ 반응

    private void sendText() {
        String text = input.getText().toString().trim();
        if (text.isEmpty()) {
            status("할 말을 적어 주세요.");
            return;
        }
        react(text);
    }

    private void react(String text) {
        if (handle == 0 || text == null) return;
        String trimmed = text.trim();
        if (trimmed.isEmpty()) return;
        lastText = trimmed;
        try {
            String json = NativePet.nativeReact(handle, trimmed);
            Reaction r = Reaction.parse(json);
            if (!r.ok) {
                status("반응을 읽지 못했어요: " + r.error);
                return;
            }
            apply(r);
        } catch (RuntimeException e) {
            status("반응 중 오류: " + e.getMessage());
        }
    }

    private void apply(Reaction r) {
        if (r == null || !r.ok) return;
        petView.setState(r.state, true);
        reactionText.setText("지금 반응   " + r.headline());
        String detail = String.format(Locale.KOREA,
                "학습 %d회 (교정 %d · 칭찬 %d) · 기분 %s · 추론 %.2fms · %s",
                r.learnSteps, r.corrections, r.praise, r.moodName, r.inferMs(),
                r.learned ? "내가 가르친 뇌" : "시드 뇌");
        detailText.setText(detail);
    }

    private void status(String text) {
        statusText.setText(text);
    }

    // ------------------------------------------------------------ 가르치기

    private void showTeachDialog() {
        if (states.isEmpty()) {
            status("상태 목록이 아직 없어요.");
            return;
        }
        if (lastText == null) {
            status("먼저 펫에게 말을 걸어 주세요.");
            Toast.makeText(this, "먼저 펫에게 말을 걸어 주세요.", Toast.LENGTH_SHORT).show();
            return;
        }

        LinearLayout box = new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        box.setPadding(dp(20), dp(12), dp(20), dp(4));

        TextView guide = new TextView(this);
        guide.setText("이 말에 어울리는 감정과 행동을 골라 주세요.\n\"" + lastText + "\"");
        guide.setTextSize(13f);
        guide.setTextColor(0xFF5A5266);
        box.addView(guide);

        TextView emotionLabel = new TextView(this);
        emotionLabel.setText("감정");
        emotionLabel.setTextSize(12f);
        emotionLabel.setTextColor(0xFF8C8496);
        LinearLayout.LayoutParams llp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        llp.topMargin = dp(10);
        box.addView(emotionLabel, llp);

        Spinner emotionSpinner = new Spinner(this);
        List<String> emotions = new ArrayList<>();
        for (int e = 0; e < 10 && e * 10 < states.size(); e++) {
            emotions.add(states.get(e * 10).emotion);
        }
        ArrayAdapter<String> ea = new ArrayAdapter<>(this,
                android.R.layout.simple_spinner_dropdown_item, emotions);
        emotionSpinner.setAdapter(ea);
        box.addView(emotionSpinner);

        TextView variantLabel = new TextView(this);
        variantLabel.setText("행동 변주");
        variantLabel.setTextSize(12f);
        variantLabel.setTextColor(0xFF8C8496);
        box.addView(variantLabel, llp);

        Spinner variantSpinner = new Spinner(this);
        List<String> variants = new ArrayList<>();
        for (int v = 0; v < 10 && v < states.size(); v++) {
            variants.add(states.get(v).variant);
        }
        ArrayAdapter<String> va = new ArrayAdapter<>(this,
                android.R.layout.simple_spinner_dropdown_item, variants);
        variantSpinner.setAdapter(va);
        box.addView(variantSpinner);

        TextView preview = new TextView(this);
        preview.setTextSize(15f);
        preview.setTextColor(0xFF2E2634);
        preview.setGravity(Gravity.CENTER);
        preview.setPadding(0, dp(12), 0, dp(4));
        box.addView(preview);

        Runnable updatePreview = () -> {
            int id = Math.max(0, emotionSpinner.getSelectedItemPosition()) * 10
                    + Math.max(0, variantSpinner.getSelectedItemPosition());
            if (id < states.size()) {
                PetState s = states.get(id);
                preview.setText(s.name + "  (id " + s.id + ")");
                petView.setState(s, true);
            }
        };
        emotionSpinner.setOnItemSelectedListener(new SimpleItemListener(updatePreview));
        variantSpinner.setOnItemSelectedListener(new SimpleItemListener(updatePreview));
        updatePreview.run();

        new AlertDialog.Builder(this)
                .setTitle("다른 반응 가르치기")
                .setView(box)
                .setPositiveButton("가르치기", (d, which) -> {
                    int id = Math.max(0, emotionSpinner.getSelectedItemPosition()) * 10
                            + Math.max(0, variantSpinner.getSelectedItemPosition());
                    teach(id);
                })
                .setNegativeButton("취소", (d, which) -> react(lastText))
                .setOnCancelListener(d -> react(lastText))
                .show();
    }

    private static final class SimpleItemListener implements android.widget.AdapterView.OnItemSelectedListener {
        private final Runnable onChange;

        SimpleItemListener(Runnable onChange) {
            this.onChange = onChange;
        }

        @Override
        public void onItemSelected(android.widget.AdapterView<?> parent, View view, int position, long id) {
            onChange.run();
        }

        @Override
        public void onNothingSelected(android.widget.AdapterView<?> parent) {
        }
    }

    private void teach(int stateId) {
        if (lastText == null || handle == 0) return;
        try {
            String json = NativePet.nativeLearn(handle, lastText, stateId);
            Reaction r = Reaction.parse(json);
            if (!r.ok) {
                status("가르치지 못했어요: " + r.error);
                return;
            }
            apply(r);
            status("가르쳤어요: \"" + lastText + "\" → " + r.state.name);
        } catch (RuntimeException e) {
            status("가르치는 중 오류: " + e.getMessage());
        }
    }

    private void praise() {
        if (lastText == null || handle == 0) {
            status("먼저 펫에게 말을 걸어 주세요.");
            Toast.makeText(this, "먼저 펫에게 말을 걸어 주세요.", Toast.LENGTH_SHORT).show();
            return;
        }
        try {
            Reaction r = Reaction.parse(NativePet.nativePraise(handle, lastText));
            if (r.ok) {
                apply(r);
                status("칭찬했어요. 이 반응이 조금 더 강해졌어요.");
            }
        } catch (RuntimeException e) {
            status("칭찬 중 오류: " + e.getMessage());
        }
    }

    private void confirmReset() {
        new AlertDialog.Builder(this)
                .setTitle("초기화")
                .setMessage("가르친 내용을 모두 지우고 처음의 시드 뇌로 돌아갈까요?")
                .setPositiveButton("초기화", (d, which) -> {
                    if (handle == 0) return;
                    Reaction r = Reaction.parse(NativePet.nativeReset(handle));
                    apply(r);
                    status("처음 상태로 돌아갔어요.");
                })
                .setNegativeButton("취소", null)
                .show();
    }

    // ------------------------------------------------------------ 음성 귀

    private void startListening() {
        if (listening) {
            stopListening();
            return;
        }
        if (checkSelfPermission(Manifest.permission.RECORD_AUDIO) != PackageManager.PERMISSION_GRANTED) {
            requestPermissions(new String[]{Manifest.permission.RECORD_AUDIO}, REQ_AUDIO);
            return;
        }
        if (!SpeechRecognizer.isRecognitionAvailable(this)) {
            status("이 기기에서는 음성 인식을 쓸 수 없어요. 텍스트로 말해 주세요.");
            return;
        }
        if (recognizer == null) {
            recognizer = SpeechRecognizer.createSpeechRecognizer(this);
            recognizer.setRecognitionListener(this);
        }
        Intent intent = new Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH);
        intent.putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL, RecognizerIntent.LANGUAGE_MODEL_FREE_FORM);
        intent.putExtra(RecognizerIntent.EXTRA_LANGUAGE, "ko-KR");
        intent.putExtra(RecognizerIntent.EXTRA_LANGUAGE_PREFERENCE, "ko-KR");
        intent.putExtra(RecognizerIntent.EXTRA_PARTIAL_RESULTS, true);
        intent.putExtra(RecognizerIntent.EXTRA_MAX_RESULTS, 3);
        intent.putExtra(RecognizerIntent.EXTRA_CALLING_PACKAGE, getPackageName());
        try {
            recognizer.startListening(intent);
            listening = true;
            petView.setListening(true);
            micButton.setText("🎙  듣는 중… (누르면 멈춤)");
            status("듣고 있어요. 편하게 말해 주세요.");
        } catch (RuntimeException e) {
            listening = false;
            petView.setListening(false);
            status("음성 인식을 시작하지 못했어요: " + e.getMessage());
        }
    }

    private void stopListening() {
        if (recognizer != null) {
            try {
                recognizer.stopListening();
            } catch (RuntimeException ignored) {
            }
        }
        finishListening();
    }

    private void finishListening() {
        listening = false;
        petView.setListening(false);
        micButton.setText("🎤  말하기");
    }

    @Override
    public void onRequestPermissionsResult(int requestCode, String[] permissions, int[] grantResults) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults);
        if (requestCode == REQ_AUDIO) {
            if (grantResults.length > 0 && grantResults[0] == PackageManager.PERMISSION_GRANTED) {
                startListening();
            } else {
                status("마이크 권한이 없어 음성으로는 들을 수 없어요. 텍스트로 말해 주세요.");
            }
        }
    }

    @Override
    public void onReadyForSpeech(Bundle params) {
        status("듣고 있어요…");
    }

    @Override
    public void onBeginningOfSpeech() {
        status("듣는 중…");
    }

    @Override
    public void onRmsChanged(float rmsdB) {
    }

    @Override
    public void onBufferReceived(byte[] buffer) {
    }

    @Override
    public void onEndOfSpeech() {
        finishListening();
    }

    @Override
    public void onError(int error) {
        finishListening();
        status(speechError(error));
    }

    @Override
    public void onResults(Bundle results) {
        finishListening();
        String text = best(results);
        if (text == null || text.trim().isEmpty()) {
            status("잘 못 들었어요. 다시 말해 주세요.");
            return;
        }
        input.setText(text);
        input.setSelection(input.getText().length());
        react(text);
        status("\"" + text + "\"");
    }

    @Override
    public void onPartialResults(Bundle partialResults) {
        String text = best(partialResults);
        if (text == null || text.trim().isEmpty()) return;
        long now = SystemClock.elapsedRealtime();
        if (now - lastPartialAt < 320) return;
        lastPartialAt = now;
        input.setText(text);
        input.setSelection(input.getText().length());
        react(text);
    }

    @Override
    public void onEvent(int eventType, Bundle params) {
    }

    private String best(Bundle bundle) {
        if (bundle == null) return null;
        ArrayList<String> list = bundle.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION);
        if (list == null || list.isEmpty()) return null;
        return list.get(0);
    }

    private String speechError(int error) {
        switch (error) {
            case SpeechRecognizer.ERROR_NO_MATCH:
                return "잘 못 들었어요. 한 번 더 말해 주세요.";
            case SpeechRecognizer.ERROR_SPEECH_TIMEOUT:
                return "아무 말도 들리지 않았어요.";
            case SpeechRecognizer.ERROR_INSUFFICIENT_PERMISSIONS:
                return "마이크 권한이 없어요.";
            case SpeechRecognizer.ERROR_RECOGNIZER_BUSY:
                return "음성 인식이 바빠요. 잠시 뒤 다시 눌러 주세요.";
            case SpeechRecognizer.ERROR_NETWORK:
            case SpeechRecognizer.ERROR_NETWORK_TIMEOUT:
                return "음성 인식 서버에 연결하지 못했어요. 텍스트로 말해 주세요.";
            default:
                return "음성 인식 오류(" + error + "). 텍스트로 말해 주세요.";
        }
    }

    // ------------------------------------------------------------ 생명주기

    @Override
    protected void onPause() {
        if (listening) stopListening();
        super.onPause();
    }

    @Override
    protected void onDestroy() {
        if (recognizer != null) {
            try {
                recognizer.destroy();
            } catch (RuntimeException ignored) {
            }
            recognizer = null;
        }
        if (handle != 0) {
            NativePet.nativeClose(handle);
            handle = 0;
        }
        super.onDestroy();
    }
}
