use rnkit_game_story::{Progress, Story, Talk, Texts};

const VILLAGE: &str = r#"
# A small village.
item 약초 "약초"
  about "숲에서 자란다."
  icon herb
  stack 5
  value heal 10

quest 약초모으기 "약초 모으기"
  need 약초 3
  give gold 50

talk 촌장
  if 약초모으기.done
    촌장: 그때는 [#ffd24a]고마웠네[/].
    end
  if 약초모으기.ready
    촌장: 정말 가져왔군!
    finish 약초모으기
    tell 폭죽
    : 금화를 받았다. 이제 {gold}개다.
  else
    촌장: 약초 세 개만 구해 주겠나?
    > 네.
      start 약초모으기
      촌장: 부탁하네.
    > [gold >= 10] 돈으로 드릴게요.
      take gold 10
    > 아니요.
      촌장: 아쉽군.
    촌장: 조심히 가게.
"#;

fn pages(story: &Story, talk: &mut Talk, progress: &mut Progress) -> Vec<String> {
    let mut all = Vec::new();
    while let Some(page) = talk.page() {
        all.push(page.text.clone());
        if !talk.next(story, progress) {
            break;
        }
    }
    all
}

#[test]
fn a_quest_from_the_first_word_to_the_reward() {
    let story = Story::parse(VILLAGE).unwrap();
    let mut progress = Progress::default();
    let mut talk = Talk::begin(&story, "촌장", &mut progress).unwrap();
    let page = talk.page().unwrap();
    assert_eq!(page.speaker, "촌장");
    let allowed: Vec<_> = page.choices.iter().map(|c| c.allowed).collect();
    assert_eq!(allowed, [true, false, true]);
    assert!(!talk.next(&story, &mut progress), "has to choose");
    assert!(!talk.choose(&story, 1, &mut progress), "has no money");
    assert!(talk.choose(&story, 0, &mut progress));
    // A conversation goes on after the game was saved and opened again.
    let saved = serde_json::to_string(&(&talk, &progress)).unwrap();
    (talk, progress) = serde_json::from_str(&saved).unwrap();
    assert_eq!(
        pages(&story, &mut talk, &mut progress),
        ["부탁하네.", "조심히 가게."]
    );
    assert!(progress.is_active("약초모으기") && !progress.is_ready(&story, "약초모으기"));

    assert_eq!(progress.add(&story, "약초", 4), 0);
    let mut talk = Talk::begin(&story, "촌장", &mut progress).unwrap();
    assert!(progress.is_active("약초모으기"), "not before it was said");
    talk.next(&story, &mut progress);
    assert_eq!(talk.take_told(), ["폭죽"]);
    let text = &talk.page().unwrap().text;
    let filled = Texts::default().fill(text, &story, &progress).into_owned();
    assert_eq!(filled, "금화를 받았다. 이제 50개다.");
    assert!(talk.next(&story, &mut progress) && talk.page().is_none());
    assert_eq!(progress.get(&story, "약초"), 1);
    assert!(progress.is_done("약초모으기"));
    let talk = Talk::begin(&story, "촌장", &mut progress).unwrap();
    assert!(talk.page().unwrap().text.contains("고마웠네"));
}

#[test]
fn a_bag_keeps_every_item() {
    let story = Story::parse(VILLAGE).unwrap();
    let mut bag = Progress::with_places(3);
    assert_eq!(bag.add(&story, "약초", 12), 0);
    let counts = |bag: &Progress| -> Vec<u32> {
        let all = bag.bag().iter();
        all.map(|s| s.as_ref().map_or(0, |s| s.count)).collect()
    };
    assert_eq!(counts(&bag), [5, 5, 2]);
    assert_eq!(bag.add(&story, "약초", 9), 6, "what did not fit");
    assert_eq!(bag.add(&story, "약초", -8), 0);
    assert_eq!(counts(&bag), [5, 2, 0]);
    assert!(bag.carry(&story, 1, 2));
    assert_eq!(counts(&bag), [5, 0, 2]);
    assert!(bag.carry(&story, 0, 2));
    assert_eq!(counts(&bag), [2, 0, 5]);
    assert!(!bag.carry(&story, 1, 0) && !bag.carry(&story, 0, 9));
    assert_eq!(bag.get(&story, "약초"), 7);
    assert_eq!(bag.resize(2).len(), 1);
    assert_eq!(bag.add(&story, "약초", -5), 3, "what was missing");
    assert_eq!(bag.add(&story, "gold", -5), 5);
    assert_eq!(bag.get(&story, "gold"), 0);
}

#[test]
fn a_reward_waits_for_room_in_the_bag() {
    let story = Story::parse(
        "item key\n  stack 1\nitem gem\nquest a\n  need open\n  give key\n  give gold 5",
    )
    .unwrap();
    let mut progress = Progress::with_places(1);
    progress.add(&story, "gem", 1);
    progress.start(&story, "a");
    assert!(!progress.finish(&story, "a"), "not ready");
    progress.set(&story, "open", 1);
    assert!(!progress.finish(&story, "a"), "no room");
    assert_eq!(progress.get(&story, "gold"), 0, "all or nothing");
    progress.add(&story, "gem", -1);
    assert!(progress.finish(&story, "a") && !progress.start(&story, "a"));
    assert_eq!(progress.get(&story, "key"), 1);
}

#[test]
fn mistakes_name_their_line() {
    for (text, line, part) in [
        ("talk a\n  hello", 2, "Name: text"),
        ("talk a\n  start b", 2, "no quest b"),
        ("talk a\n  talk b", 2, "no talk b"),
        ("talk a\n   A: x", 2, "two spaces"),
        ("talk a\n    A: x", 2, "too far"),
        ("talk a\n  A: x\n    B: y", 3, "below"),
        ("talk a\n  if b.gone\n    end", 2, ".ready"),
        ("talk a\n  > [gold > 1 go", 2, "close"),
        ("talk a\n  else\n    end", 2, "no if"),
        ("item a\n  stack 0", 2, "stack"),
        ("item a\nitem a", 2, "twice"),
        ("item a b", 1, "quotes"),
        ("hello", 1, "start with item"),
        ("quest a\n  need b -3", 2, "not a name"),
    ] {
        let error = Story::parse(text).unwrap_err();
        assert_eq!(error.line, line, "{text:?} {error}");
        assert!(error.to_string().contains(part), "{text:?} {error}");
    }
    // A circle without a sentence ends instead of hanging the game.
    let story = Story::parse("talk a\n  talk b\ntalk b\n  talk a").unwrap();
    let talk = Talk::begin(&story, "a", &mut Progress::default()).unwrap();
    assert!(talk.page().is_none());
}

#[test]
fn a_game_is_readable_before_it_is_translated() {
    let story = Story::parse(VILLAGE).unwrap();
    let english = Texts::parse(
        r#"{"약초": "Herb", "금화를 받았다. 이제 {gold}개다.": "You have {gold} gold {now}."}"#
            .as_bytes(),
    )
    .unwrap();
    assert_eq!(english.get("약초"), "Herb");
    assert_eq!(english.get("아니요."), "아니요.");
    let missing = english.missing(&story);
    assert!(missing.contains(&"아니요.") && !missing.contains(&"약초"));
    let template = english.template(&story);
    assert!(template.contains(r#""약초": "Herb""#) && template.contains(r#""아니요.": """#));
    // What the translator got can be read again.
    assert_eq!(
        Texts::parse(template.as_bytes()).unwrap().missing(&story),
        missing
    );
    assert!(Texts::parse(b"[1]").is_err() && Texts::parse(br#"{"a":"b","a":"c"}"#).is_err());
}

#[test]
fn files_share_one_story_and_mistakes_name_their_file() {
    let items = ("items", "item gem\n  icon gem_red\nquest dig\n  need gem 1");
    let story = Story::parse_files([
        (
            "mine",
            "talk miner\n  start dig\n  Miner: Go.\n  > Yes\n  > No",
        ),
        items,
    ])
    .unwrap();
    assert_eq!(story.icons().collect::<Vec<_>>(), ["gem_red"]);
    assert_eq!(story.most_choices(), 2);
    let error = Story::parse_files([items, ("mine", "talk a\n  start digg")]).unwrap_err();
    assert_eq!(error.to_string(), "mine · Line 2: there is no quest digg.");
}

#[test]
fn achievements_come_once_and_scores_keep_the_best() {
    use rnkit_game_story::Scores;
    let text = "achievement rich \"Rich\"\n  need gold 100\nachievement end \"The end\"\n  secret";
    let story = Story::parse(text).unwrap();
    let mut progress = Progress::default();
    assert!(progress.new_achievements(&story).is_empty());
    progress.add(&story, "gold", 100);
    assert_eq!(progress.new_achievements(&story), ["rich"]);
    progress.add(&story, "gold", -50);
    assert!(progress.new_achievements(&story).is_empty() && progress.has_reached("rich"));
    assert!(progress.reach(&story, "end") && !progress.reach(&story, "end"));
    let mut race = Scores::lowest(2);
    assert_eq!(race.add("A", 50), Some(1));
    assert_eq!(race.add("B", 40), Some(1));
    assert_eq!(race.add("C", 50), None);
    let mut points = Scores::highest(3);
    assert_eq!((points.add("A", 5), points.add("B", 5)), (Some(1), Some(2)));
    assert_eq!(points.best()[0].name, "A");
}

#[test]
fn what_was_bought_is_given_once() {
    use rnkit_game_story::Delivery;
    let text = "item gem\n  stack 100\nproduct com.example.gems \"Gems\"\n  give gem 100\nproduct no_ads\n  keep";
    let story = Story::parse(text).unwrap();
    let mut progress = Progress::with_places(2);
    let buy = |progress: &mut Progress, product, id| progress.deliver(&story, product, id);
    assert_eq!(buy(&mut progress, "com.example.gems", "1"), Delivery::Now);
    assert_eq!(
        buy(&mut progress, "com.example.gems", "1"),
        Delivery::Before
    );
    assert_eq!(buy(&mut progress, "com.example.gems", "2"), Delivery::Now);
    assert_eq!(
        buy(&mut progress, "com.example.gems", "3"),
        Delivery::NoRoom
    );
    assert_eq!(progress.get(&story, "gem"), 200);
    assert!(!progress.owns("no_ads"));
    assert_eq!(progress.deliver(&story, "no_ads", "4"), Delivery::Now);
    assert_eq!(
        progress.deliver(&story, "no_ads", "restored"),
        Delivery::Before
    );
    assert!(progress.owns("no_ads"));
    assert_eq!(progress.deliver(&story, "other", "5"), Delivery::Unknown);
}
