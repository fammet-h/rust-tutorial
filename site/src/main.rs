use std::sync::Arc;

use leptos::prelude::*;
use serde::Deserialize;

const INTRODUCTION_YAML: &str = include_str!("../../exams/introduction.yaml");
const BASIC_YAML: &str = include_str!("../../exams/basic.yaml");
const PRACTICAL_YAML: &str = include_str!("../../exams/practical.yaml");
const SITE_CONFIG_YAML: &str = include_str!("../config.yaml");

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SiteConfig {
    page_title: String,
    meta_description: String,
    theme_color: String,
    locale: String,
    language_name: String,
    language_version: String,
    release_url: String,
    brand_mark: String,
    brand_name: String,
    eyebrow: String,
    title: String,
    subtitle: String,
    body: String,
    highlights: Vec<String>,
    disclaimer: String,
    quiz_aria_label: String,
    quiz_kicker: String,
    documentation_label: String,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ExamConfig {
    id: String,
    name: String,
    duration_minutes: usize,
    description: String,
    coverage: Vec<Coverage>,
    questions: Vec<Question>,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Coverage {
    topic: String,
    question_count: usize,
}

#[derive(Clone, Deserialize)]
struct Question {
    topic: String,
    prompt: String,
    options: Vec<String>,
    answer: usize,
    explanation: String,
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}

fn make_order(total: usize, shuffle: bool) -> Vec<usize> {
    let mut order: Vec<usize> = (0..total).collect();
    if shuffle {
        for index in (1..total).rev() {
            let swap_index = (js_sys::Math::random() * (index + 1) as f64) as usize;
            order.swap(index, swap_index);
        }
    }
    order
}

#[component]
fn App() -> impl IntoView {
    let site: SiteConfig = serde_yaml_ng::from_str(SITE_CONFIG_YAML)
        .expect("site/config.yaml must be valid");
    if let Some(document) = web_sys::window().and_then(|window| window.document()) {
        document.set_title(&site.page_title);
        if let Some(root) = document.document_element() {
            let _ = root.set_attribute("lang", &site.locale);
        }
        if let Ok(Some(meta)) = document.query_selector("meta[name='description']") {
            let _ = meta.set_attribute("content", &site.meta_description);
        }
        if let Ok(Some(meta)) = document.query_selector("meta[name='theme-color']") {
            let _ = meta.set_attribute("content", &site.theme_color);
        }
    }
    let exam_list: Vec<ExamConfig> = vec![
        serde_yaml_ng::from_str(INTRODUCTION_YAML).expect("exams/introduction.yaml must be valid"),
        serde_yaml_ng::from_str(BASIC_YAML).expect("exams/basic.yaml must be valid"),
        serde_yaml_ng::from_str(PRACTICAL_YAML).expect("exams/practical.yaml must be valid"),
    ];
    for exam in &exam_list {
        assert_eq!(exam.questions.len(), 40, "each exam must contain exactly 40 questions");
        assert_eq!(exam.coverage.iter().map(|item| item.question_count).sum::<usize>(), 40,
            "coverage allocation must add up to 40 for {}", exam.id);
        for question in &exam.questions {
            assert_eq!(question.options.len(), 4, "every question must be multiple-choice with four options");
            assert!(question.answer < question.options.len(), "answer index must point to an option");
        }
    }
    let exams = Arc::new(exam_list);
    let total = 40usize;
    let heading_exams = exams.clone();
    let badge_exams = exams.clone();
    let picker_exams = exams.clone();
    let description_exams = exams.clone();
    let active_exams = exams.clone();
    let result_exams = exams.clone();
    let highlight_tags = site.highlights.iter().map(|label| {
        view! { <span>{label.clone()}</span> }
    }).collect_view();

    let (started, set_started) = signal(false);
    let (finished, set_finished) = signal(false);
    let (current, set_current) = signal(0usize);
    let (selected, set_selected) = signal(None::<usize>);
    let (score, set_score) = signal(0usize);
    let (answers, set_answers) = signal(vec![None::<usize>; total]);
    let (selected_exam, set_selected_exam) = signal(0usize);
    let (shuffle_mode, set_shuffle_mode) = signal(false);
    let (order, set_order) = signal((0..total).collect::<Vec<_>>());

    let next_question = move |_| {
        if current.get() + 1 == total {
            set_finished.set(true);
        } else {
            set_current.update(|index| *index += 1);
            set_selected.set(None);
        }
    };

    let start_exams = exams.clone();
    let start = move |_| {
        let question_total = start_exams[selected_exam.get()].questions.len();
        set_order.set(make_order(question_total, shuffle_mode.get()));
        set_answers.set(vec![None; question_total]);
        set_current.set(0);
        set_selected.set(None);
        set_score.set(0);
        set_finished.set(false);
        set_started.set(true);
    };

    let restart = move |_| {
        set_order.set(make_order(total, shuffle_mode.get()));
        set_answers.set(vec![None; total]);
        set_current.set(0);
        set_selected.set(None);
        set_score.set(0);
        set_finished.set(false);
        set_started.set(false);
    };

    let progress = move || {
        if started.get() {
            if finished.get() { total } else { current.get() + 1 }
        } else {
            0
        }
    };
    let progress_percent = move || format!("width: {}%", progress() * 100 / total.max(1));

    view! {
        <header class="topbar">
            <a class="brand" href="#top" aria-label=site.page_title.clone()>
                <span class="brand-mark">{site.brand_mark.clone()}</span>
                <span>{site.brand_name.clone()}</span>
            </a>
        </header>

        <main id="top" class="layout">
            <section class="intro" aria-labelledby="page-title">
                <p class="eyebrow"><span class="dot"></span>{site.eyebrow.clone()}</p>
                <h1 id="page-title">{site.title.clone()}</h1>
                <p class="lede">{site.subtitle.clone()}</p>
                <div class="meta-row">{highlight_tags}</div>
                <div class="note">
                    <span class="note-icon">"✳"</span>
                    <p>{site.body.clone()}</p>
                </div>
                <p class="fineprint">{site.disclaimer.clone()}</p>
            </section>

            <section class="quiz-card" aria-label=site.quiz_aria_label.clone()>
                <div class="quiz-head">
                    <div>
                        <p class="section-kicker">{site.quiz_kicker.clone()}</p>
                        <h2>{move || heading_exams[selected_exam.get()].name.clone()}</h2>
                    </div>
                    <span class="level">{move || format!("{} QUESTIONS", badge_exams[selected_exam.get()].questions.len())}</span>
                </div>
                <div class="progress-row">
                    <span>{move || if finished.get() { "完了".to_string() } else if started.get() { "解答中".to_string() } else { "レベルを選択".to_string() }}</span>
                    <span>{move || format!("{} / {}", progress(), total)}</span>
                </div>
                <div class="progress-track" role="progressbar" aria-label="解答の進捗" aria-valuemin="0" aria-valuemax=total aria-valuenow=progress>
                    <span style=progress_percent></span>
                </div>

                <div hidden=move || started.get()>
                    <div class="question-area">
                        <div class="exam-grid">
                            {move || picker_exams.iter().enumerate().map(|(index, exam)| {
                                let exam = exam.clone();
                                let scope_summary = exam.coverage.iter()
                                    .filter(|area| area.question_count > 0)
                                    .map(|area| area.topic.as_str())
                                    .collect::<Vec<_>>().join("・");
                                let breakdown = exam.coverage.iter().map(|area| {
                                    view! { <li><span>{area.topic.clone()}</span><b>{format!("{}問", area.question_count)}</b></li> }
                                }).collect_view();
                                view! {
                                    <article class="exam-option" class:exam-option-selected=move || selected_exam.get() == index>
                                        <button class="exam-select" on:click=move |_| set_selected_exam.set(index)>
                                            <span class="exam-option-title">{exam.name.clone()}</span>
                                            <span class="exam-count">{format!("{}問 ・ {}分", exam.questions.len(), exam.duration_minutes)}</span>
                                            <span class="exam-scope-label">"出題範囲"</span>
                                            <span class="exam-scope-summary">{scope_summary}</span>
                                        </button>
                                        <details class="exam-breakdown">
                                            <summary>"分野別の出題数"</summary>
                                            <ul>{breakdown}</ul>
                                        </details>
                                    </article>
                                }
                            }).collect_view()}
                        </div>
                        <div class="order-picker">
                            <span>"出題順"</span>
                            <button class:mode-selected=move || !shuffle_mode.get() on:click=move |_| set_shuffle_mode.set(false)>"順番通り"</button>
                            <button class:mode-selected=move || shuffle_mode.get() on:click=move |_| set_shuffle_mode.set(true)>"シャッフル"</button>
                        </div>
                        <p class="selected-description">{move || description_exams[selected_exam.get()].description.clone()}</p>
                        <button class="primary-button" on:click=start>
                            "試験をはじめる "<span aria-hidden="true">"→"</span>
                        </button>
                    </div>
                </div>
                <div hidden=move || !started.get() || finished.get()>
                    <QuestionView
                        exams=active_exams
                        exam_index=selected_exam
                        order=order
                        current=current
                        selected=selected
                        set_selected=set_selected
                        set_score=set_score
                        set_answers=set_answers
                        total=total
                        language_name=site.language_name.clone()
                        language_version=site.language_version.clone()
                        release_url=site.release_url.clone()
                        documentation_label=site.documentation_label.clone()
                        on_next=next_question
                    />
                </div>
                <div hidden=move || !finished.get()>
                    <ResultView
                        exams=result_exams
                        exam_index=selected_exam
                        order=order
                        answers=answers
                        score=score
                        total=total
                        language_name=site.language_name.clone()
                        language_version=site.language_version.clone()
                        release_url=site.release_url.clone()
                        documentation_label=site.documentation_label.clone()
                        on_retry=restart
                    />
                </div>

                <div class="quiz-foot"><span>"INSTANT FEEDBACK"</span><span>"● 学習モード"</span></div>
            </section>
        </main>
    }
}

#[component]
fn QuestionView(
    exams: Arc<Vec<ExamConfig>>,
    exam_index: ReadSignal<usize>,
    order: ReadSignal<Vec<usize>>,
    current: ReadSignal<usize>,
    selected: ReadSignal<Option<usize>>,
    set_selected: WriteSignal<Option<usize>>,
    set_score: WriteSignal<usize>,
    set_answers: WriteSignal<Vec<Option<usize>>>,
    total: usize,
    language_name: String,
    language_version: String,
    release_url: String,
    documentation_label: String,
    on_next: impl Fn(leptos::ev::MouseEvent) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let progress_exams = exams.clone();
    let prompt_exams = exams.clone();
    let option_exams = exams.clone();
    let answer_exams = exams.clone();
    let explanation_exams = exams.clone();
    let docs_exams = exams.clone();
    view! {
        <div class="question-area">
            <p class="q-number">
                {move || {
                    let question = question_at(&progress_exams, exam_index.get(), &order.get(), current.get());
                    format!("QUESTION {:02} · {}", current.get() + 1, question.topic)
                }}
            </p>
            <h3 class="prompt">{move || question_at(&prompt_exams, exam_index.get(), &order.get(), current.get()).prompt}</h3>
            <div class="options" role="group" aria-label="回答を選択">
                {move || {
                    let question = question_at(&option_exams, exam_index.get(), &order.get(), current.get());
                    question.options.iter().enumerate().map(|(index, option)| {
                        let option_text = option.clone();
                        let answer = question.answer;
                        let question_index = current.get();
                        view! {
                            <button
                                class="option"
                                class:correct=move || selected.get().is_some() && index == answer
                                class:incorrect=move || selected.get() == Some(index) && index != answer
                                disabled=move || selected.get().is_some()
                                on:click=move |_| {
                                    if selected.get().is_none() {
                                        set_selected.set(Some(index));
                                        if index == answer { set_score.update(|value| *value += 1); }
                                        set_answers.update(|values| values[question_index] = Some(index));
                                    }
                                }
                            >
                                <span class="choice-letter">{format!("{}.", char::from(b'A' + index as u8))}</span>
                                " "{option_text}
                            </button>
                        }
                    }).collect_view()
                }}
            </div>

            <div class="explanation" hidden=move || selected.get().is_none()>
                <strong>{move || {
                    let question = question_at(&answer_exams, exam_index.get(), &order.get(), current.get());
                    if selected.get() == Some(question.answer) { "正解です。" } else { "ここを確認しましょう。" }
                }}</strong>
                " "{move || question_at(&explanation_exams, exam_index.get(), &order.get(), current.get()).explanation}
                <div class="explanation-meta">
                    <a href=move || docs_url(&question_at(&docs_exams, exam_index.get(), &order.get(), current.get()).topic) target="_blank" rel="noopener noreferrer">
                        {format!("{} ↗", documentation_label)}
                    </a>
                    <span>
                        {format!("{} stable {} · ", language_name, language_version)}
                        <a href=release_url.clone() target="_blank" rel="noopener noreferrer">"リリース情報"</a>
                    </span>
                </div>
                <div class="next-row">
                    <button class="next-button" on:click=on_next>
                        {move || if current.get() + 1 == total { "結果を見る →" } else { "次の問題 →" }}
                    </button>
                </div>
            </div>
        </div>
    }
}

#[component]
fn ResultView(
    exams: Arc<Vec<ExamConfig>>,
    exam_index: ReadSignal<usize>,
    order: ReadSignal<Vec<usize>>,
    answers: ReadSignal<Vec<Option<usize>>>,
    score: ReadSignal<usize>,
    total: usize,
    language_name: String,
    language_version: String,
    release_url: String,
    documentation_label: String,
    on_retry: impl Fn(leptos::ev::MouseEvent) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let result_exams = exams.clone();
    view! {
        <div class="result-view">
            <p class="section-kicker">"PRACTICE COMPLETE"</p>
            <div class="result-score">{move || score.get()}<span>{format!(" / {total}")}</span></div>
            <h3>{move || if score.get() >= 32 { "よくできました。" } else if score.get() >= 20 { "いい調子です。解説を復習してみましょう。" } else { "解説を読みながら、もう一度挑戦してみましょう。" }}</h3>
            <p>
                "回答した全ての問題を振り返れます。参照バージョン: "
                <a href=release_url target="_blank" rel="noopener noreferrer">{format!("{} stable {}", language_name, language_version)}</a>
            </p>
            <div class="review-list">
                {move || (0..total).map(|index| {
                    let order = order.get();
                    let question = question_at(&result_exams, exam_index.get(), &order, index);
                    let answer = question.answer;
                    let docs = docs_url(&question.topic);
                    view! {
                        <div class="review-item">
                            <b>{format!("{:02} · {}", index + 1, if answers.get()[index] == Some(answer) { "正解" } else { "復習" })}</b>
                            <br/>{format!("{} — {}", question.topic, question.explanation)}
                            <br/><a href=docs target="_blank" rel="noopener noreferrer">{format!("{} ↗", documentation_label)}</a>
                        </div>
                    }
                }).collect_view()}
            </div>
            <div class="result-actions">
                <button class="primary-button" on:click=on_retry>"もう一度挑戦する "<span>"↻"</span></button>
            </div>
        </div>
    }
}

fn question_at(exams: &[ExamConfig], exam_index: usize, order: &[usize], position: usize) -> Question {
    let index = order.get(position).copied().unwrap_or(position);
    exams[exam_index].questions[index].clone()
}

fn docs_url(topic: &str) -> &'static str {
    match topic {
        "開発環境" => "https://doc.rust-lang.org/cargo/guide/",
        "コーディング規約" => "https://doc.rust-lang.org/clippy/",
        "Rustの言語仕様" => "https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html",
        "構造体・トレイト" => "https://doc.rust-lang.org/book/ch10-02-traits.html",
        "型システム" => "https://doc.rust-lang.org/book/ch10-01-syntax.html",
        "テキスト処理" => "https://doc.rust-lang.org/book/ch08-02-strings.html",
        "日付・時刻" => "https://doc.rust-lang.org/std/time/index.html",
        "データ型・アルゴリズム" => "https://doc.rust-lang.org/std/primitive.slice.html",
        "OS・ランタイムサービス" => "https://doc.rust-lang.org/std/env/",
        "ファイル・ディレクトリ" => "https://doc.rust-lang.org/std/fs/",
        "データフォーマット" => "https://docs.rs/serde_json/latest/serde_json/",
        "インターネット上のデータ" => "https://docs.rs/reqwest/latest/reqwest/",
        "テスト" => "https://doc.rust-lang.org/book/ch11-01-writing-tests.html",
        "デバッグ" => "https://doc.rust-lang.org/cargo/reference/profiles.html",
        "暗号関連" => "https://doc.rust-lang.org/std/hash/struct.DefaultHasher.html",
        "変数とミュータビリティ" | "定数" | "シャドーイング" => "https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html",
        "型" | "タプル" | "配列" | "整数型" | "文字型" => "https://doc.rust-lang.org/book/ch03-02-data-types.html",
        "関数" => "https://doc.rust-lang.org/book/ch03-03-how-functions-work.html",
        "条件分岐" | "ループ" | "範囲" => "https://doc.rust-lang.org/book/ch03-05-control-flow.html",
        "所有権" => "https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html",
        "借用" | "可変借用" => "https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html",
        "構造体" => "https://doc.rust-lang.org/book/ch05-01-defining-structs.html",
        "メソッド" => "https://doc.rust-lang.org/book/ch05-03-method-syntax.html",
        "列挙型と Option" => "https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html",
        "パターンマッチ" => "https://doc.rust-lang.org/book/ch06-02-match.html",
        "モジュール" => "https://doc.rust-lang.org/book/ch07-02-defining-modules-to-control-scope.html",
        "可視性" => "https://doc.rust-lang.org/book/ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html",
        "コレクション" | "ベクター" => "https://doc.rust-lang.org/book/ch08-01-vectors.html",
        "文字列" => "https://doc.rust-lang.org/book/ch08-02-strings.html",
        "エラー処理" => "https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html",
        "ジェネリクス" => "https://doc.rust-lang.org/book/ch10-01-syntax.html",
        "トレイト" => "https://doc.rust-lang.org/book/ch10-02-traits.html",
        "クロージャ" => "https://doc.rust-lang.org/book/ch13-01-closures.html",
        "イテレーター" => "https://doc.rust-lang.org/book/ch13-02-iterators.html",
        "Cargo" => "https://doc.rust-lang.org/cargo/guide/",
        "マクロ" => "https://doc.rust-lang.org/book/ch20-05-macros.html",
        _ => "https://doc.rust-lang.org/book/",
    }
}
