<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets/banner-light.svg">
    <img alt="mgngr - مكتبة MTProto بلغة Rust، المرحلة 0" src="assets/banner-light.svg" width="100%">
  </picture>
</p>

<p align="center">
  <a href="https://github.com/mgnegypt/mgngr/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/mgnegypt/mgngr/actions/workflows/ci.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="الرخصة: Apache-2.0" src="https://img.shields.io/badge/license-Apache--2.0-blue"></a>
  <img alt="MSRV: Rust 1.101.0" src="https://img.shields.io/badge/MSRV-1.101.0-orange">
</p>

<p align="center"><a href="README.md">English</a></p>

**mgngr** مكتبة Rust غير رسمية لتيليجرام، مكتوبة مباشرة على MTProto
وTL من وثائق البروتوكول الرسمية، وتعمل Bot وUserbot. ليست تابعة
لتيليجرام ولا مرتبطة به.

> **الحالة بصدق: المرحلة 0.** هذا الريبو يحتوي حاليًا على هيكل
> الـworkspace فقط (سبعة crates فارغة زائد `xtask`) والتوثيق.
> CI يعمل على كل pull request وعلى الدفع إلى `main` (fmt وclippy
> بـ`-D warnings` واختبارات وcargo-deny). لا يوجد client يعمل بعد،
> ولا شيء منشور على crates.io،
> ولا توجد أي أرقام أداء. كل ما لم يُبنَ بعد موسوم **planned**
> (مخطط).

## الواجهة المستهدفة (planned، لا تُبنى بعد)

المثال التالي هو الشكل المستهدف للواجهة العامة من
[`docs/PLAN.md`](docs/PLAN.md). وهو **planned**: لا يُبنى على أي
شيء موجود في هذا الريبو اليوم.

```rust
// Planned target API - not implemented, does not compile yet.
let bot: Client<Bot> = Client::builder(api_id, api_hash)
    .session(SqliteSession::open("bot.session")?)
    .flood_wait(FloodWait::Auto { max: Duration::from_secs(60) })
    .parallel_transfers(8)
    .bot(&token)
    .await?;

// Raw API: any schema function, callable from day one (planned).
let config = bot.invoke(&tl::functions::help::GetConfig {}).await?;

// Helper API (planned).
bot.send_message(chat, "hello").await?;
```

## المميزات (كلها planned)

- **planned** - الـraw API كاملًا: أي function في TL schema تُنادى
  بـ`invoke`، بأنواع مولدة للـconstructors والـfunctions.
- **planned** - محرك ذكي فوق الخام: تنقل بين الـDCs، ومعالجة
  FloodWait، وpeer cache، وupdates مع استرجاع الفجوات، ونقل ملفات.
  المحرك يساعد ولا يمنع شيئًا غير حدود تيليجرام نفسها.
- **planned** - Bot وUserbot بنفس الأهمية: `Client<Bot>` و
  `Client<User>` يتشاركان طبقة الخام، والفصل في الدوال المساعدة
  فقط.
- **planned** - TL وMTProto مكتوبان يدويًا (بما فيه وضع IGE) من
  الوثائق الرسمية؛ وprimitives التشفير من crates موثوقة فقط. لا
  مكتبة MTProto تُقرأ أو تُنسخ أو يُعتمد عليها.
- **planned** - قلب بروتوكول sans-IO (`mgngr-proto`) يدخله الوقت
  والعشوائية من الخارج، فيُختبر منطق البروتوكول بشكل حتمي ويُعمل
  له fuzz.
- **planned** - تأخير مقاس: لتأخير المكتبة نفسها ميزانية وقياسات
  قبل أي ادعاء سرعة. لا أرقام موجودة بعد.

برا v1: المحادثات السرية، المكالمات، PFS، Bot HTTP API، ومطابقة
واجهة أي مكتبة أخرى.

## المعمارية

```text
crates/
  mgngr-tl-parser   قراءة الـschema
  mgngr-tl          الأنواع المولدة + serialize/deserialize
  mgngr-proto       منطق MTProto، من غير I/O ولا tokio
  mgngr-net         transports, proxy, reconnect
  mgngr-engine      DCs, invoke, sessions, peers, updates, files
  mgngr             الواجهة العامة
  mgngr-bench       القياس والمقارنة (مش بيتنشر)
xtask/              توليد الكود
```

اتجاه الاعتماد من تحت لفوق فقط:
`tl -> proto -> net -> engine -> mgngr`، و`tl-parser` يستخدمه
`xtask` بس. الـworkspace يمنع `unsafe`، ويستخدم edition 2024،
ويثبّت Rust 1.101.0 toolchain وMSRV معًا.

## المراحل

جدول نطاق ثابت من [`docs/PLAN.md`](docs/PLAN.md). حالة المهام
الحية في `tasks/` لا هنا. لا مرحلة تبدأ قبل عبور بوابة التي قبلها
بدليل.

| المرحلة | النطاق |
|---|---|
| 0 | الأساس: الريبو وهيكل الـworkspace والـCI والـREADME |
| 1 | TL: قراءة الـschema وتوليد الكود وبوابات roundtrip وfuzz |
| 2 | Proto: إنشاء auth_key وتشفير MTProto 2.0 ورسائل الخدمة |
| 3 | Net: الـtransports وإعادة الاتصال والـproxy وبوابة حية على test DC |
| 4 | Engine: invoke متوازي وmigration وFloodWait وجلسات وpeers |
| 5 | الدخول: Bot وUser و2FA ودخول QR |
| 6 | Updates: تتبع pts/qts/seq واسترجاع الفجوات والـhandlers |
| 7 | الملفات: رفع وتنزيل متوازي وCDN واستئناف |
| 8 | الدوال المساعدة: رسائل وmedia وcallback وentities وأعضاء وسجل |
| 9 | التثبيت والإصدار: مراجعة أمان وsoak test وتوثيق و0.1.0 |

الحالة الحالية: المرحلة 0، هيكل فقط، كما في الأعلى.

## التشغيل

يحتاج Rust 1.101.0 المثبَّت (`rust-toolchain.toml` يختاره تلقائيًا
مع rustup).

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check   # يحتاج cargo-deny 0.22.3
```

لا يوجد client يُشغَّل بعد؛ الأوامر أعلاه تتحقق من الـworkspace
الفاضي محليًا، وهي نفس الأوامر التي يشغّلها CI على كل pull
request ودفع إلى main.

## الرخصة

Apache-2.0، انظر [`LICENSE`](LICENSE).
