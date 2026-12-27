# AGENTS.md: قواعد العمل في mgngr

ملخص ملزم لأقسام 1 و2 و6 من `docs/PLAN.md`. عند التعارض، الخطة
والـdocs الرسمية تكسبان ويُبلَّغ الـLead. لا emoji في الكود أو
التوثيق أو الـcommits أو الـworkflows.

## 1. على الخام: المصادر والممنوعات

- TL وMTProto ووضع IGE يُكتبون يدويًا من مواصفات تيليجرام الرسمية
  فقط: TL وschema (صيغة `.tl` معتمدة) وإنشاء auth_key والتشفير
  ورسائل الخدمة والنقل والأمان والدخول و2FA والـDCs والـupdates
  والملفات وCDN والإعدادات والأخطاء، كلها على core.telegram.org
  كما في جدول قسم 1 من الخطة.
- عناوين الـDCs ومفاتيح RSA من my.telegram.org، يضعها محمود في
  `docs/server-info.md`.
- كود العملاء الرسميين (TDLib وTelegram Desktop) مرجع عند غموض
  المواصفة فقط، بلا نسخ، وبسبب مسجل في `docs/DECISIONS.md`.
  ملف `api.tl` بيانات لا كود، ويجوز نسخه من المصدر الرسمي.
- ممنوع نسخ أو قراءة كود Pyrogram أو Kurigram أو Telethon أو
  grammers أو أي مكتبة MTProto، وممنوع أن تكون dependency.
  الاستثناء الوحيد: grammers dependency في `mgngr-bench` للمقارنة،
  ومن غير قراءة كوده.
- الشغل كله في هذا الريبو الجديد. ريبو `mgngram` القديم لا يُلمس
  ولا يُنسخ منه.
- ممنوع كتابة primitives تشفير: AES وSHA وPBKDF2 والعشوائية من
  crates موثوقة.
- الـdependencies المسموحة فقط: `tokio`، `bytes`، `aes`، `ctr`،
  `sha1`، `sha2`، `hmac`، `pbkdf2`، `getrandom`، مكتبة big
  integers، `flate2`، `thiserror`، `tracing`، `rusqlite` (feature
  اختياري)، `bytestring`، `crc32fast`، `zeroize`، `futures-core`،
  وللاختبار `proptest` و`criterion` و`cargo-fuzz`. أي إضافة تحتاج
  سطر تبرير في `docs/DECISIONS.md` قبل دخولها. المرحلة 0: صفر
  dependencies.

## 2. المعمارية والقرارات الثابتة

```text
crates/
  mgngr-tl-parser   قراءة الـschema
  mgngr-tl          الأنواع المولدة + serialize/deserialize
  mgngr-proto       منطق MTProto، من غير I/O ولا tokio
  mgngr-net         transports, proxy, reconnect
  mgngr-engine      DCs, invoke, sessions, peers, updates, files
  mgngr             الواجهة العامة
  mgngr-bench       القياس والمقارنة (مش بيتنشر)
xtask/           توليد الكود
```

- اتجاه الاعتماد من تحت لفوق فقط: `tl → proto → net → engine →
  mgngr`، و`tl-parser` يستخدمه `xtask` بس.
- `#![forbid(unsafe_code)]` وedition 2024. آخر Rust stable وقت
  البدء (1.101.0) مثبَّت في `rust-toolchain.toml` وهو نفسه
  `rust-version`؛ كل stable جديد في PR لوحده.
- `async fn` وasync closures المدمجة، من غير `async-trait`.
  الـfutures العامة `Send`. `Client` handle خفيف:
  `Clone + Send + Sync`.
- المفاتيح والأسرار تُمسح من الذاكرة (`zeroize`)، ولا تظهر في
  logs أو `Debug`.
- `mgngr-proto` sans-IO: الوقت والعشوائية يدخلان من الخارج، فكل
  شيء قابل لاختبار حتمي.
- Zero-copy: `Bytes` و`BytesMut`، وتشفير IGE في نفس الـbuffer.
- الأنواع المولدة (تُحسم قبل المرحلة 1 ولا تتغير): `bytes` تصبح
  `Bytes`، و`string` تصبح `ByteString` (UTF-8 تالف: نسخة lossy
  بدل رمي الرسالة)، والـvariants الكبيرة في `Box`.
- كل الـchannels محدودة الحجم؛ لا queue يكبر بلا سقف.
- الكود المولد بـ`cargo xtask gen`، يُعمل له commit، وCI يتحقق
  أنه محدث.
- `unwrap` و`expect` و`panic` ممنوعة خارج الاختبارات. أي بيانات
  من الشبكة غير موثوقة.
- المحرك يساعد ولا يمنع: لا حد غير حدود تيليجرام نفسها، و`invoke`
  الخام مفتوح لأي `Client` والخادم يقبل أو يرفض. الفصل بين
  `Client<Bot>` و`Client<User>` في الدوال المساعدة فقط.
- ميزانية التأخير (رسالة أقل من 4KB، release، خادم وهمي في
  الذاكرة): من `invoke` للكتابة على الـsocket أقل من 1ms p99،
  ومن وصول الـframe لبداية الـhandler أقل من 1ms p99 والـqueue
  فارغة. أرقام أولية تُراجع بعد أول قياس، وكسرها يوقف الدمج.
  قواعدها: `TCP_NODELAY`، لا timer يؤخر طلبًا للتجميع، الـacks
  تركب على الرسائل الخارجة، task للقراءة وtask للكتابة والقراءة
  لا تنتظر كود المستخدم، الشغل الثقيل خارج الـreactor، الملفات
  على اتصالات منفصلة، SQLite في thread لوحده،
  `FloodWait::Auto` يوقف الطلب صاحب الخطأ فقط، وكل طلب له
  توقيتات `queued` و`written` و`received` و`delivered` في
  `tracing`.

## 6. شغل الـagents

### الأدوار

- **Lead:** يقسم المرحلة لمهام، ويملك `docs/` والعقود بين الـcrates.
- **Builder:** مهمة واحدة في crate واحد.
- **Reviewer:** agent غير الكاتب؛ يراجع على المواصفة لا على وصف الـPR.
- **Live tester:** يشغّل البوابات الحية ويسجل النتيجة.

### القواعد

- مهمة = branch = PR صغير (حوالي 600 سطر مكتوب يدويًا كحد إرشادي).
- لا builderان على نفس الـcrate في نفس الوقت.
- الحالة في ملف لكل مهمة `tasks/NNN.md`. ممنوع تحديث حالة في
  README (تعارضات دمج)؛ جدول مراحله ثابت يصف النطاق فقط.
- تغيير عقد بين crates يحتاج PR منفصلًا من الـLead.
- أي كلام عن «خلص» معه الأمر المنفذ ونتيجته.
- المواصفة الغامضة: اسأل أو سجّل القرار. ممنوع التخمين.
- لا مرحلة تبدأ قبل عبور بوابة التي قبلها بدليل.

### التواصل والبحث

- الـagents يتواصلون مباشرة: سؤال وتنسيق وطلب مراجعة. أي تغيير
  يمس عقدًا بين crates يُتفق عليه أولًا ويعتمده الـLead.
- المحادثة ليست سجلًا: أي قرار يُكتب في `docs/DECISIONS.md` أو
  `tasks/NNN.md` وإلا كأنه لم يحدث.
- قبل أي بحث: راجع `docs/research/`، ومن بحث الموضوع يُسأل بدل
  إعادة البحث. لا كود قبل ملف بحث (قسم 7).
- الـReviewer يناقش الـBuilder لكن يحكم على الكود والمواصفة لا
  على شرحه.

### الأسرار والاختبار الحي

- `MG_API_ID` و`MG_API_HASH` و`MG_BOT_TOKEN` و`MG_USER_SESSION`
  من GitHub secrets أو environment فقط، ولا تُكتب في بحث أو كود.
- `*.session` و`.env` في `.gitignore`.
- الـtest DC للـhandshake و`getConfig` فقط؛ أرقام `99966XYYYY`
  العشوائية لم تعد تنشئ حسابات (2026). الدخول والـupdates
  والملفات ببوت اختبار وحساب مخصص على الإنتاج، والإرسال لـSaved
  Messages أو شات اختبار فقط، وبلا إرسال جماعي.
- الاختبارات الحية workflow يدوي، لا على PRs من الخارج.

### قالب المهمة

```markdown
# Task NNN: العنوان
Phase:            Crate:
المصدر: رابط القسم في docs الرسمية
البحث: docs/research/NNN.md
المطلوب:
برا النطاق:
الاختبارات المطلوبة (منها السلبية):
أوامر التحقق:
الحالة: todo | doing | review | done
الدليل:
```

### تعريف «خلص»

1. `cargo fmt --check` و`cargo clippy --all-targets -- -D warnings`
   و`cargo test` ناجحة.
2. اختبارات للنجاح والفشل.
3. rustdoc للواجهة العامة.
4. ملف البحث موجود، والـReviewer فتح روابطه وتأكد منها.

المرحلة تنتهي عندما تكون كل مهامها done وبوابتها (الحية إن لزمت)
معبورة بدليل.
