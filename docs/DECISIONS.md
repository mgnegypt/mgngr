# القرارات

سجل قرارات mgngr. أي قرار لا يُكتب هنا أو في `tasks/NNN.md` كأنه لم
يحدث (قسم 6 من `docs/PLAN.md`). الأحدث في الأسفل.

## 2026-12-27: قرارات المرحلة 0

المصدر: `docs/research/001.md` (بحث قبل كود، قسم 7).

1. **الاسم والريبو:** `mgngr` في `mgnegypt/mgngr`. بحث crates.io
   بتاريخ 2026-12-27 لم يُرجع نتائج؛ الاسم غير محجوز، ولا يُحجز
   فعليًا إلا بأول نشر خارج المرحلة 0.
2. **ظهور الريبو:** private افتراضيًا حتى قرار محمود (قسم 9).
   الـbadges والـscreenshots تُكتب كما في قسم 8 الآن، ولن تظهر
   علنًا ما دام الريبو private؛ لا تُستبدل بادعاءات.
3. **Rust:** 1.101.0 (صدر 2026-12-24) مثبَّت في
   `rust-toolchain.toml`، وهو نفسه `rust-version` (الـMSRV)،
   edition 2024، `#![forbid(unsafe_code)]`. كل stable جديد في PR
   لوحده.
4. **CI:** `ubuntu-26.04` و`actions/checkout@v7` و`cargo-deny`
   0.22.3 مثبَّت برقم صريح. الفحوص: fmt وclippy بـ`-D warnings`
   وtest و`cargo deny check`.
5. **fuzz smoke:** لا targets قبل المرحلة 1 و`cargo-fuzz` يحتاج
   nightly ضد تثبيت stable، فالـjob الحالي موسوم proto-test smoke
   ويشغّل اختبارات `mgngr-proto` فقط، بلا ادعاء تغطية fuzz.
6. **الرخصة:** `LGPL-3.0-or-later` مطبَّقة مؤقتًا في `Cargo.toml`
   و`deny.toml` والـREADME. only مقابل or-later، وLGPL مقابل
   MIT/Apache-2.0، غير محسومين وبانتظار قرار محمود (قسم 9).
7. **حالة README:** جدول مراحل ثابت يصف النطاق فقط، بلا عمود حالة
   يُحدَّث مع المهام (قسم 6 ضد قسم 8)؛ الحالة الحية في
   `tasks/NNN.md`، وسطر المرحلة الحالية يُراجع عند عبور بوابة فقط.
8. **هيكل الـworkspace:** سبعة crates زائد `xtask` كهياكل فارغة بلا
   وظيفة، تحقيقًا لبوابة «workspace فاضي» وهيكل قسم 2 معًا. اتجاه
   الاعتماد من تحت لفوق فقط: `tl → proto → net → engine → mgngr`،
   و`tl-parser` يستخدمه `xtask` بس.
9. **Dependencies: صفر.** المرحلة 0 بلا أي dependency خارجي.
   المسموح لاحقًا قائمة قسم 1 فقط، وأي إضافة تحتاج سطر تبرير هنا
   قبل دخولها، وفحص رخصة وadvisories بـ`cargo-deny` (قسم 7).
10. **الـREADME والبانرات:** إنجليزي وعربي برابط متبادل، بانرات SVG
    متحركة أصلية (CSS، تحترم `prefers-reduced-motion`) بلا شعار
    تيليجرام وبلا خطوط أو صور خارجية، وتصريح unofficial، وكل غير
    منفذ موسوم planned، والمثال target API لا يُبنى بعد، ولا ادعاء
    سرعة قبل benchmark.

## 2026-12-27: حسم ظهور الريبو والرخصة

محمود قرر الريبو **public** لا private، وأنشأ `mgnegypt/mgngr`
public بملف `LICENSE` بنص Apache License 2.0 في الـinitial commit.
بناءً عليه الرخصة **Apache-2.0** في `Cargo.toml` و`deny.toml`
والـREADMEين، وبهذا يُحسم بندا قسم 9 (الظهور والرخصة) ويُستبدل
بهذا القرار البندان 2 و6 أعلاه.

## 2026-12-27: بادج CI محذوف حتى يدخل الـworkflow

مراجعة PR #1 وجدت أن README يدّعي CI وبادجه يرجع 404، لأن
`.github/workflows/ci.yml` لم يدخل الريبو: دفع ملف workflows
يرجع `403 Resource not accessible by integration` من جهتي
الـagents الاثنين، أي أن تطبيق GitHub بلا صلاحية workflows على
هذا الريبو. القرار: حذف بادج CI وادعاء وجود CI من READMEين حتى
يدخل الـworkflow فعليًا، ويعود البادج في نفس التغيير. الـworkflow
جاهز نصيًا في تعليق PR #1 ليضيفه محمود أو يمنح الصلاحية، وبوابة
المرحلة 0 لا تُعد معبورة قبل CI أخضر وAnnotations مقروءة.

## 2026-12-27: الـworkflow دخل وبادج CI عاد

أضاف محمود `.github/workflows/ci.yml` يدويًا على `main` عند
`daa9137`، وحُدّث فرع PR #1 منه فعمل CI على الـPR: run
`52049649130` أخضر (check وfuzz-smoke) وصفحة الـrun بلا قسم
Annotations. عاد بادج CI إلى READMEين في نفس التغيير الذي سجل
هذا، كما اشترط القرار السابق. بوابة المرحلة 0 لا تُعد معبورة
قبل دليل README في light وdark وعرض موبايل ومراجعة الـReviewer.

## 2026-12-27: قرارات مرحلة 1 TL

المصدر: `docs/research/002.md`.

1. **الـschema:** رسمي Layer 225 مثبَّت في `schema/api.tl`
   (2356 combinator) و`schema/mtproto.tl` (54)، بتاريخ 2026-12-27.
2. **Dependencies جديدة من قائمة قسم 1:** `bytes` 1.12.2 و`bytestring`
   1.6.1 لأنواع السلك المولدة، و`crc32fast` 1.5.6 في xtask للتحقق
   من أرقام combinators، و`proptest` 1.12.0 للاختبار فقط.
3. **CRC32:** الرقم المكتوب في الـschema هو المعتمد. طابق CRC32
   في 1881 combinator، والباقي 520 مسجل في
   `schema/crc-exceptions.txt` كأرقام تاريخية بعد تغيير الحقول.
4. **Object و!X:** `RawObject` بbytes خام محفوظة، بلا نوع مخترع.
5. **features:** لكل namespace في mgngr-tl، وكل feature تفعّل
   تبعياتها وتبعيات الـroot، والافتراضي الكل.
6. **fuzz:** target في `crates/mgngr-tl/fuzz` يحتاج nightly،
   وفك عشوائي proptest يعمل في CI stable بلا ادعاء fuzz حقيقي.
   خطوة إعادة توليد في CI تحتاج تعديل workflow، وصلاحية
   workflows غير متاحة للـagents، فتُسجل كفجوة صريحة.

## 2026-12-27: عقد تشفير الرسائل ورسائل الخدمة (المرحلة 2، مقترح للاعتماد)

المصدر: `docs/research/005.md`. لا كود قبل مراجعة الـagent الآخر
واعتماد هذا العقد؛ تعديله بعد الاعتماد بـPR عقد منفصل (قسم 6).
وُضع هذا القسم قبل قسم عقد TL لا في آخر الملف حتى لا يتعارض
دمجًا مع إضافة عقد auth_key الموازية في PR5؛ التاريخ يحفظ
الترتيب الزمني.

1. **التقسيم:** هذا الجزء بحث تشفير الرسائل ورسائل الخدمة
   ومهام 022-026، والـagent الآخر بحث auth_key وDH وRSA_PAD
   ومهام 017-021. لا يلمس أيٌّ ملفات الآخر.
2. **توافق بلا تعارض مع عقد auth_key:** `Entropy` القابل
   للفشل و`ClockSample` نفسهما من بحث 004، وتنفيذ AES-256-IGE
   واحد في `mgngr-proto` يعيد هذا الجانب استعماله في نفس
   الـbuffer، و`AuthKeyMaterial` ينتقل بالملكية إلى `Proto`
   بلا Clone، وauth_key zeroize عند الإسقاط ولا يظهر في
   Debug أو logs أو أخطاء.
3. **sans-IO:** واجهة قسم 2 (`push` و`poll_transmit` و
   `handle_input` و`poll_event` و`poll_timeout` و
   `handle_timeout`) بلا I/O ولا tokio ولا وقت أو عشوائية
   نظام؛ الوقت والEntropy من برا، وكل الـqueues محدودة
   الحجم، ولا timer يؤخر طلب مستخدم للتجميع، والإقرارات
   تركب على الخارج التالي.
4. **فحوص الاستقبال:** `auth_key_id` مطابق لمفتاح proto
   (الصفر مرفوض)، ونص مشفر مضاعف 16 غير فارغ، وmsg_key
   بـSHA256 بعد الفك وقبل أي نتيجة، وأي خطأ قبله بنفس نتيجة
   فشله وخطأ واحد غير كاشف عن أي فحص فشل؛
   `padding = plaintext_len - 32 - length` بين 12 و1024
   وlength يقبل القسمة على 4 والجسم يُستهلك بالضبط؛
   session_id لجلسة نشطة؛ msg_id الوارد فردي وغير مكرر وفي
   نافذة 30 قدام و300 ورا بعد يقين الوقت. container يُتحقق
   رسالةً رسالة (msg_id/seq_no/bytes بلا بقايا، وإقرار
   الداخلي لا الـcontainer) ويُسقط كله عند أي فشل داخلي،
   وgzip طبقة واحدة بفك متدفق يتوقف عند السقف قبل الحجز
   فوقه. أي فشل: الرسالة تُرمى كلها ولا معلومة منها تُستخدم
   ويُطلب قفل الاتصال وإعادة فتحه من net/engine.
4ب. **سلوك الخدمة وsalt:** عقد السلوك في بحث 005 ملزم:
   state_req/resend باتجاهيهما مع احتفاظ صادر محدود وfallback
   state info، detailed/all info تحديث إقرار فقط، rpc_result
   مطابقة طلب قائم ورفض مكرر/مجهول، ping/pong ومؤقت
   ping_delay_disconnect عند المحرك لا proto، msg_copy فك
   مع dedup وإقرار، constructor مجهول حدث typed بلا إقرار،
   وتجميع container مما هو queued فقط بلا timer. future
   salts حدث حفظ persistent مربوط بـauth_key، واختيار
   بالنافذة valid_since/valid_until، وقبول وارد ضمن مهلته،
   واعتماد server_salt من new_session_created بعد تحقق
   first_msg_id فقط، وتصحيح وقت bad_msg 16/17 مع رتابة
   msg_id وseq_no لا ترجع.
5. **حدود مقترحة تُحسم في مهمة 022 قبل الكود:** ذاكرة آخر
   1024 msg_id وارد، وحد فك gzip ‏64MiB، وحد إطار وارد
   صريح في عقد handle_input، واحتفاظ صادر محدود عددًا
   وبايتات، ومهلة إقرار مستقل 60 ثانية من أقدم غير مقرّ أو
   أكثر من 16. أرقام مقترحة للمراجعة لا حقائق مواصفة؛
   المواصفة صامتة عنها وقسم 4 يطلب حدًا. بوابة fuzz في
   مهمة 026 بأمر cargo-fuzz ومدة ودليل صريحين، وغير معبورة
   حتى يتوفر دليل التشغيل الحقيقي.
6. **dependencies:** من قائمة قسم 1 فقط عند الحاجة وبسطر
   تبرير وفحص cargo-deny: `aes` و`sha2` للتشفير، و`sha1`
   لـauth_key_id، و`flate2` لـgzip_packed، و`zeroize`
   للأسرار، و`bytes` القائم. لا getrandom داخل proto ولا
   primitives مكتوبة يدويًا؛ IGE وحده يكتب في proto.
7. **خارج النطاق:** PFS وtemp keys وsecret chats خارج v1،
   وhttp_wait نقل HTTP خارج مرحلة 2، ومفاتيح RSA وDCs من
   محمود في `docs/server-info.md` قبل بوابة حية؛ غيابها لا
   يمنع هذا البحث والمهام.

## 2026-12-27: عقد توليد أنواع TL (المرحلة 1، مقترح للاعتماد)

المصدر: `docs/research/003.md`. لا كود توليد قبل مراجعة الـagent الآخر
واعتماد هذا العقد؛ تعديله بعد الاعتماد بـPR عقد منفصل (قسم 6).

1. **تقسيم المرحلة 1:** الـagent الآخر بحث الـparser والـschema
   (بحث 002، مهام 005-011، Layer 225 رسميًا)، وهذا الجزء بحث توليد
   الأنواع والعقود ومهامها (بحث 003، مهام 012-016). لا يلمس أيٌّ
   ملفات الآخر، والـlayer يُثبَّت في مهمة الـschema عند صاحبه.
2. **شكل الأنواع:** متعدد الـconstructors يصبح `enum` بـvariants
   مسماة كاملة، وأحادي الـconstructor يصبح `struct`، والـfunction
   تصبح `struct` مربوطة بردها بـ`TlFunction::Response`. modules حسب
   الـnamespace وملف مولّد لكل namespace.
3. **خريطة الأساسيات:** `string` إلى `ByteString` (lossy عند تلف
   UTF-8)، `bytes` إلى `Bytes`، `Bool` و`true` إلى `bool`،
   `Vector<T>` إلى `Vec<T>`، `int128`/`int256` إلى مصفوفات بايتات،
   `Object` إلى `RawTlObject`، وحقول `flags` لا تظهر في الـAPI بل
   تُحسب من `Option` و`bool`.
4. **عقد الفك:** أخطاء مسمّاة `TlError`، حدود عمق وطول وعدد قبل
   الحجز، وconstructor أو بت flags غير معروف خطأ صريح لا تخطٍّ
   صامت. الصورة الـbare داخلية والـboxed هي الافتراضية العامة.
5. **المولّد:** `cargo xtask gen` من `schema/*.tl` عبر الـparser
   وحده، مخرج ملتزم حتمي، و`--check` في CI، وتحقق CRC32 والرقم
   المكتوب في الـschema هو المعتمد مع استثناءات موثقة بالسبب.
6. **dependencies هذا الجزء** (من قائمة قسم 1، تُضاف في مهامها بفحص
   `cargo-deny`): `bytes` و`bytestring` و`thiserror` لـ`mgngr-tl`،
   و`crc32fast` لـ`xtask`، و`proptest` و`criterion` للاختبار
   والقياس.

7. **إصلاحات مراجعة العقد الستة (2026-12-27):** بت flags المشترك
   بين حقلين أو أكثر يصبح `Option` لمجموعة مولّدة واحدة لا خيارات
   مستقلة؛ لا `Debug` مشتق على الأنواع المولّدة بل يدوي يحجب
   الحقول الحساسة و`RawTlObject` يطبع الطول فقط؛ حد العمق 128 في
   توقيع الفك عبر `TlReader` فلا يعيد التداخل تصفيره؛ رد الـwrapper
   ذي `query:!X` هو `X::Response`؛ `flags:int` حقل عادي ظاهر وكلمة
   flags هي المعلنة بنوع `#` فقط وشرطي على غيرها خطأ توليد؛ فرض
   `gen --check` باختبار xtask داخل `cargo test` الحالي زائد خطوة
   workflow تُطلب من محمود، و`cargo deny check` خطوة CI قائمة
   يُذكر ناتجها وrunها في دليل كل مهمة تضيف dependency.

## 2026-12-27: عقد auth_key وDH وRSA_PAD (المرحلة 2، مقترح للاعتماد)

المصدر: `docs/research/004.md`. لا كود قبل مراجعة الـagent الآخر
واعتماد هذا العقد؛ تعديله بعد الاعتماد بـPR عقد منفصل (قسم 6).

1. **التقسيم:** هذا الجزء بحث auth_key وDH وRSA_PAD ومهام 017-021،
   والـagent الآخر بحث تشفير الرسائل ورسائل الخدمة ومهامه بعده.
   لا يلمس أيٌّ ملفات الآخر.
2. **sans-IO:** آلة حالة صريحة في `mgngr-proto`، Entropy والوقت من
   برا، مدخل واحد لكل رد ومخرج إرسال أو اكتمال واحد، ولا قبول رد
   خارج الترتيب أو إعادة استعمال nonces بعد فشل أمني.
3. **التحققات:** تطابق nonces، pq بعاملين أوليين مختلفين، مفتاح
   RSA موثوق بالبصمة فقط، SHA1 قبل استعمال server DH، dh_prime
   أولي آمن 2048-bit وشرط g المنشور، وحدود g_a وg_b القوية،
   وnew_nonce_hash حسب نوع dh_gen.
4. **الأسرار:** CSPRNG عبر Entropy الخارجي، zeroize للمواد
   المؤقتة وauth_key عند الإسقاط، وDebug محجوب، ولا أسرار في
   أخطاء أو logs. لا primitives تشفير مكتوبة يدويًا؛ AES وSHA من
   crates مسموحة ووضع IGE في proto.
5. **dependencies:** aes وsha1 وsha2 وzeroize من قائمة قسم 1 عند
   الحاجة، ومكتبة big integers واحدة تحسم في مهمة 017 بفحص
   docs.rs وRustSec والرخصة قبل دخولها.
6. **حدود صريحة:** PFS وtemp keys خارج v1. مفاتيح RSA وDCs من
   محمود في `docs/server-info.md` قبل تضمين إنتاج أو بوابة حية؛
   غياب الملف لا يمنع البحث والمهام وvectors الرسمية.
7. **إصلاحات مراجعة العقد الخمسة (2026-12-27):** مدخل proto
   payload واحد بلا transport header وبحد عام 1024 بايت وحد أضيق
   لكل حالة، وClockSample monotonic وunix في الإنشاء والاستلام
   والمهلة، وmessage_id صادر متزايد ووارد `mod 4 = 1`، ومهلة رد
   30 ثانية بإعادة الإطار حرفيًا حتى 10 دقائق؛ سقوف قبل الحجز
   لكل حقل، منها بصمات 64 وencrypted_answer من 576 إلى 592
   وretry ثلاث مرات؛ Miller-Rabin بـ64 قاعدة جديدة من Entropy
   لكل من dh_prime ونصفه، بلا قبول جزئي أو إكمال خلفي؛ جدول
   ترتيب بايتات صريح للـnonces والبصمة وaux_hash وnew_nonce_hash
   وsalt والأعداد الكبيرة وTL bytes؛ وIGE واحد في mgngr-proto
   يعمل في نفس الـbuffer، والإطار والأسرار المؤقتة تُمسح على كل
   مسار، ولا plaintext سري في Bytes، ومكتبة big integers تُرفض
   إن لم يمكن ضبط نسخ الأس والمفتاح ومسحها.
8. **إصلاحات مراجعة العقد الأربعة (2026-12-27):** لا `dc_id`
   خام في واجهة handshake؛ `DcTarget` بمعرف أساسي `1..=9999`
   وبيئة إنتاج/اختبار وmedia غير CDN وترميز وحيد
   `sign * (id + test*10000)`، وpayload النقل 4 بايتات `-404`
   و`-444` يصنف قبل إطار TL في كل حالة انتظار، الأول يفرض
   handshake جديدًا كليًا والثاني تصحيح الهدف بلا قلب تلقائي؛
   توليد `b` في `[2, dh_prime-2]` وبسقف 128 مرشحًا لكل
   محاولة DH ثم خطأ terminal؛ فك `pq` بـPollard-Brent حتمي
   وميزانية 2,000,000 تقييم و128 إعادة بدء ثم خطأ terminal،
   ولا قبول إلا عاملين أوليين مختلفين؛ وfuzz مهمة 021 بأمر
   `cargo +nightly fuzz run --fuzz-dir crates/mgngr-proto/fuzz auth_key_handshake -- -max_total_time=300 -timeout=10 -max_len=1024 -rss_limit_mb=2048 -print_final_stats=1`
   مع corpus بذور ودليل نسخ وعدد تنفيذات، بلا ادعاء تغطية من
   `fuzz-smoke` على stable.

## 2026-12-28: عقد واجهة mgngr-proto وحدوده (مهمة 022، للاعتماد)

المصدر: `docs/research/005.md` وقسم عقد التشفير والخدمة أعلاه
المعتمد في PR6. هذا القسم يحسم المفتوح فيه؛ لا كود تنفيذ قبل
مراجعة الـagent الآخر واعتماد هذا العقد، وتعديله بعد الاعتماد
بـPR عقد منفصل (قسم 6). مهام 023-026 تنفذ هذا العقد حرفيًا.
أُصلح عند `9635a36` بعد مراجعة مانعة بستة حاجبات؛ كل حاجب
محسوم أدناه بنص صريح لا بتخمين عند التنفيذ.

### الواجهة

```rust
/// نفس تعريف بحث 004 المعتمد حرفيًا (PR5)؛ لا نسخة ثانية
/// ولا adapter: نوع واحد يخدم handshake وProto.
pub struct ClockSample {
    pub monotonic: Instant,
    pub unix: Duration, // منذ Unix epoch
}

pub trait Entropy: Send {
    fn try_fill(&mut self, buf: &mut [u8]) -> Result<(), EntropyError>;
}

pub struct RequestId(u64); // ثابت عبر إعادة الإرسال، لا يُعاد استعماله

impl<R: Entropy> Proto<R> {
    pub fn new(key: AuthKeyMaterial, salts: Vec<FutureSalt>,
               now: ClockSample, rng: R) -> Result<Self, ProtoError>;
    pub fn push(&mut self, body: Bytes, content_related: bool)
        -> Result<RequestId, ProtoError>;
    pub fn poll_transmit(&mut self, now: ClockSample,
                         out: &mut BytesMut) -> Result<bool, ProtoError>;
    pub fn handle_input(&mut self, now: ClockSample,
                        frame: BytesMut) -> Result<(), ProtoError>;
    pub fn poll_event(&mut self) -> Option<Event>;
    pub fn poll_timeout(&self) -> Option<Instant>;
    pub fn handle_timeout(&mut self, now: ClockSample)
        -> Result<(), ProtoError>;
    // بدء رسائل خدمة من المحرك (حاجب 6):
    pub fn ping(&mut self, disconnect_delay: Option<Duration>)
        -> Result<RequestId, ProtoError>;
    pub fn drop_answer(&mut self, request: RequestId)
        -> Result<(), ProtoError>;
    pub fn destroy_session(&mut self, session_id: i64)
        -> Result<RequestId, ProtoError>;
    // دورة حياة الجلسة (حاجب 6):
    pub fn reset_session(&mut self, now: ClockSample)
        -> Result<(), ProtoError>;
    pub fn into_auth_key(self) -> AuthKeyMaterial;
}
```

- `Entropy` و`ClockSample` و`EntropyError` هي تعريفات بحث 004
  نفسها باسم `try_fill` وتوقيعه حرفيًا؛ أي اختلاف اسم أو توقيع
  بين handshake وProto خطأ عقد لا يُصلح بـadapter.
- كل مسار يستهلك Entropy قابل للفشل ويرجع `Result`: توليد
  padding عند التشفير في `poll_transmit`، و`session_id` جديد
  في `reset_session`، وأي عمل مهلة في `handle_timeout`.
  فشل Entropy خطأ `ProtoError::Entropy` مسمى، لا panic ولا
  بايتات صفرية، ولا إطار نصف مشفر يخرج: عند الفشل لا يُلحق
  شيء بـ`out` ولا تتقدم حالة الرسالة، ويعاد المحاولة بالنداء
  التالي.
- دلالة `poll_transmit`: يُلحق على `out` ولا يمسحه أبدًا،
  وإطار مشفر واحد كامل في النداء الواحد. `Ok(true)` يعني
  أُلحق إطار واحد؛ `Ok(false)` يعني لا شيء قابل للإرسال الآن
  (queue فارغ ولا إقرارات ولا خدمة معلقة) فقط، لا «محجوب»:
  الحجب بسبب غياب salt خطأ `NoValidSalt` صريح (أدناه)،
  والمحرك يكرر النداء حتى `Ok(false)` بعد كل `push` وكل
  `handle_input` وكل مهلة.
- `poll_transmit` يجمع container مما هو queued لحظة النداء
  فقط، بلا أي timer انتظار للتجميع (ميزانية التأخير قسم 2)،
  والإقرارات تركب على الخارج التالي.
- `AuthKeyMaterial` ينتقل بالملكية إلى `Proto` بلا `Clone`،
  وzeroize عند الإسقاط، ولا يظهر في `Debug` أو logs أو أخطاء.
  تنفيذ AES-256-IGE واحد في `mgngr-proto` يعيد جانب auth_key
  استعماله في نفس الـbuffer؛ لا نسخة ثانية.
- `push` يرفض typed عند امتلاء queue الصادر عددًا أو بايتات
  (الحدود أدناه) ولا يحجز بلا سقف؛ الجسم المملوك `Bytes`
  بلا plaintext سري مشترك، وإطار وارد مملوك يُمسح نصه الصريح
  على كل مسار.
- `handle_input` إطار مشفر واحد كامل بلا transport header؛
  أي فشل فحص يعطي نفس `ProtoError::InvalidFrame` الواحد غير
  الكاشف عن أي فحص فشل، والرسالة تُرمى كلها ولا معلومة منها
  تُستخدم، وقفل الاتصال وإعادة فتحه قرار net/engine.
- أخطاء محلية typed منفصلة عن `InvalidFrame` ولا تكشف أسرارًا:
  `QueueFull` و`Entropy` و`NoValidSalt` و`FrameTooLarge`.
  لا `unwrap`/`expect`/`panic` خارج الاختبارات.

### دورة حياة الجلسة والطلب

- `Proto` يعيش عبر reconnect بنفس `session_id` ونفس حالة
  الطلبات والإقرارات: المحرك يحتفظ بالمثيل ويعيد فتح النقل
  فقط، ولا يعيد إنشاء Proto عند كل اتصال.
- جلسة جديدة بـ`reset_session` فقط: `session_id` جديد من
  Entropy (فشله خطأ ولا تتغير الحالة)، تصفير seq_no وذاكرة
  dedup والإقرارات المعلقة، وكل طلب معلق ينتهي بحدث
  `RequestFailed { reason: SessionReset }` قبل أي إرسال
  بالجلسة الجديدة؛ auth_key وsalts يبقيان. رد متأخر لطلب
  منتهٍ يُرفض كمجهول ولا يصل للمحرك.
- استرجاع المفتاح بـ`into_auth_key(self)` وحده عند إيقاف
  المحرك أو نقل الجلسة؛ لا طريقة أخرى تخرج المفتاح، وإسقاط
  Proto بلا استرجاع يمسح المفتاح بـzeroize.
- بدء رسائل الخدمة من المحرك بطرق صريحة لا بتعرف proto على
  جسم `push`: `ping(None)` يبني `ping` و`ping(Some(delay))`
  يبني `ping_delay_disconnect` ومؤقت القطع ملكية المحرك/net
  (proto يعرضه عبر `poll_timeout` فقط ولا يقطع بنفسه)،
  و`drop_answer(request)` يبني `rpc_drop_answer` ويعلّم
  الطلب منتهيًا من جهة الاستلام، و`destroy_session(id)`
  لجلسة أخرى بنفس auth_key. أجسام `push` لا تُفسر كخدمة أبدًا.
- إنهاء الطلب حدث دائمًا لا تعليق صامت: إخلاء طلب معلق من
  الاحتفاظ الصادر، أو تعذر إعادة إرساله بعد bad_msg، أو
  `reset_session`، كلها تصدر `RequestFailed { request,
  reason }` مرة واحدة، وبعدها أي رد له مجهول يُرفض.

### الأحداث

`Event` مغلق وحقول كل variant محددة هنا، لا `{ .. }`:

```rust
pub enum Event {
    RpcResult { request: RequestId, body: Bytes },
    RpcError { request: RequestId, body: Bytes },
    Update { body: Bytes },
    NewSession { first_msg_id: i64, unique_id: i64 },
    PersistSalts(Vec<FutureSalt>),
    UnknownService { constructor_id: u32 },
    UnknownBadMsg { bad_msg_id: i64, error_code: i32 },
    TimeCorrected { offset_seconds: i64 },
    RequestFailed { request: RequestId, reason: FailReason },
}
pub enum FailReason { Evicted, ResendImpossible, SessionReset }
```

- `RpcResult`/`RpcError` بعد مطابقة طلب قائم فقط؛ المكرر أو
  المجهول يُرفض typed ولا يصل للمحرك ولا يغيّر حالة.
- `NewSession` بعد تحقق `first_msg_id` ضد أول msg_id أرسلناه
  في هذه الجلسة؛ `server_salt` المرافق لا يخرج في الحدث بل
  يُعتمد داخليًا ويصدر معه `PersistSalts`.
- `PersistSalts` حدث حفظ persistent مربوط بـauth_key يصدر
  عند قبول `future_salts` متحقق الـreq_msg_id أو اعتماد
  `server_salt`، ولا يُسقط أبدًا بسبب امتلاء queue (أدناه).
- `UnknownBadMsg` لكود `bad_msg_notification` غير معروف
  مستقبليًا: حدث بسجل، بلا إقرار وبلا إعادة عمياء وبلا
  تغيير حالة؛ الأكواد المعروفة تُعالج داخل proto كما في
  بحث 005 ولا تصدر هذا الحدث.
- `TimeCorrected.offset_seconds` هو فرق (وقت السيرفر ناقص
  الوقت المحلي) بعد تصحيح bad_msg 16/17 المتحقق.
- قاعدة تصنيف constructor الوارد: proto يعرف مجموعة معرفات
  خدمة MTProto المثبتة في `schema/mtproto.tl` فقط. المعرف
  المعروف يُعالج داخل proto؛ معرف خدمة مثبت غير منفذ بعد
  يصدر `UnknownService { constructor_id }` بلا إقرار
  content-related وبلا قفل اتصال؛ وكل معرف آخر `Update`
  لأن proto لا يفك أنواع API. constructor خدمة مستقبلي غير
  موجود في الـschema المثبت لا يمكن تمييزه من تحديث API
  عند هذه الطبقة، فيصل `Update` ويُرفض typed عند طبقة TL
  في المحرك؛ هذا حد معلن لا تخمين.
- سلوك الخدمة نفسه (state/resend باتجاهيهما، detailed/all
  info تحديث إقرار فقط، ping/pong، msg_copy) داخل proto
  كما في بحث 005.

### salts: جلب استباقي واسترداد وفحص

- اختيار salt الصادر بالنافذة `valid_since <= now <
  valid_until` (الأحدث عند التداخل). الوارد يُقبل الحالي أو
  المستقبلي ضمن نافذته أو القديم ضمن مهلة 1800 ثانية بعد
  انتهائه.
- جلب استباقي: proto نفسه يطلب `get_future_salts` بـ`num=64`
  (الحد الأقصى في المواصفة 1..64، اختيار proto لا المحرك)
  عندما لا يغطي أي salt معروف لحظة `now + 900` ثانية،
  ويعرض لحظة بدء الجلب عبر `poll_timeout`؛ الطلب داخلي
  بمعرف لا يخرج للمحرك ورده المتحقق يصدر `PersistSalts`.
  لا طلب ثانٍ أثناء طلب جلب قائم.
- استرداد الاستنفاد: لو انتهت كل salts قبل الجلب، لا إرسال
  عادي بـsalt منتهٍ و`poll_transmit` يرجع `NoValidSalt`
  للرسائل العادية، لكن proto يرسل `get_future_salts` وحده
  مشفرًا بأحدث salt منتهٍ متوقعًا `bad_server_salt`؛ عند
  وصوله يُعتمد `new_server_salt` ويصدر `PersistSalts`
  وتُعاد الرسائل المعلقة به. لو لم يوجد أي salt أصلًا
  (قائمة فارغة عند الإنشاء) يُستعمل `server_salt` من
  `AuthKeyMaterial` كنافذة مفتوحة حتى أول `bad_server_salt`
  أو `future_salts`، فلا حالة بلا مخرج. فشل الاسترداد
  المتكرر قرار محرك: جلسة جديدة بـ`reset_session` أو إيقاف،
  وproto لا يقلب بيئة ولا يخترع salt.
- فحص القوائم قبل الحجز: مدخل `Proto::new` حتى 128 salt،
  ورد `future_salts` حتى العدد المطلوب (64)؛ كل نافذة
  `valid_since < valid_until` ومدتها حتى 3600 ثانية،
  والتكرار بنفس قيمة salt يُدمج بالأوسع نافذة. رد يخالف
  أي شرط يُرمى كله بلا تغيير حالة وبلا `PersistSalts`،
  ويُعاد الجلب عند المهلة التالية؛ مدخل إنشاء مخالف خطأ
  `ProtoError` typed عند `new`.

### الحدود المحسومة

أرقام عقد لا حقائق مواصفة؛ المواصفة صامتة عنها وقسم 4 يطلب
حدًا. كل ثابت في الكود جنبه تعليق يربط هذا القسم، وتغيير أي
رقم بـPR عقد مع دليل قياس أو حادث.

| الحد | القيمة |
|---|---|
| ذاكرة msg_id الوارد (dedup) | آخر 1024 معرفًا، إخلاء الأقدم |
| حد فك gzip_packed | 64MiB فك متدفق يتوقف قبل الحجز فوقه، طبقة واحدة والمتداخل مرفوض typed |
| حد الإطار الوارد | 16MiB؛ فوقه `FrameTooLarge` قبل أي فك |
| حد جسم `push` الواحد | 16MiB؛ فوقه `FrameTooLarge` قبل الحجز في queue |
| احتفاظ الصادر لإعادة الإرسال | 1024 رسالة و16MiB، إخلاء الأقدم مع `RequestFailed`، وبعد الإخلاء fallback هو state info |
| queue الصادر | 1024 رسالة و16MiB بايتات مجمعة؛ الامتلاء رفض `QueueFull` |
| queue الأحداث | 1024 حدثًا و32MiB بايتات مجمعة؛ `PersistSalts` مستثنى من سقف البايتات لأنه محدود بـ64 salt ولا يُسقط |
| إقرارات معلقة | حتى 8192 معرفًا لكل constructor كما في المواصفة، وتجميع منفصل |
| إقرار مستقل | أكثر من 16 غير مقرّ، أو مهلة 60 ثانية من أقدم غير مقرّ عبر `poll_timeout` |

- دلالة امتلاء queue الأحداث ذرية: `handle_input` يفحص
  أسوأ حالة أحداث الإطار (عددًا وبايتات، container حتى
  1024 رسالة داخلية) قبل أي تغيير حالة أو إقرار أو قبول
  salt. لو لا تتسع، يرجع `QueueFull` والإطار يُرمى كله
  بلا آثار جزئية وبلا إقرار وبلا فقد `PersistSalts`،
  والمحرك يفرغ الأحداث ثم يعيد الاتصال والمزامنة
  (difference) لاسترداد ما رُمي؛ لا معالجة جزئية أبدًا.
- فيض الإقرارات فوق 8192 معرفًا: تُرسل أقدم دفعة إقرار
  فورًا في أول `poll_transmit` تالٍ مقسمة على أكثر من
  constructor عند الحاجة، ولا يُسقط معرف إقرار صامتًا.
- container وارد حتى 1024 رسالة بلا تداخل ويُتحقق رسالةً
  رسالة ويُسقط كله عند أي فشل داخلي، وإقرار الداخلي لا
  الـcontainer، كما في بحث 005.
- تصحيح الوقت من bad_msg 16/17 بعد تحقق أن msg_id المذكور
  أرسلناه فعلًا، مع رتابة msg_id الصادر وseq_no لا يرجعان
  أبدًا داخل الجلسة مهما رجع الوقت.

### dependencies

من قائمة قسم 1 فقط عند الحاجة في مهامها وبسطر تبرير وفحص
`cargo deny check` بدليله: `aes` و`sha2` للتشفير، و`sha1`
لـauth_key_id، و`flate2` لـgzip_packed، و`zeroize` للأسرار،
و`bytes` القائم. لا `getrandom` داخل proto (العشوائية عبر
`Entropy`) ولا primitives مكتوبة يدويًا؛ IGE وحده يكتب هنا.

## 2026-12-28: اختيار مكتبة big integers (مهمة 017)

`crypto-bigint` 0.7.12 (آخر مستقرة وقت الفحص 2026-12-28، رخصة
Apache-2.0 OR MIT) هي مكتبة big integers الوحيدة: مصممة للتشفير
بزمن ثابت، وضرب Montgomery بmodulus فردي يغطي RSA وDH،
و`zeroize` يمسح قيمة الأس والناتج وقيم Montgomery form التي
نملكها، وfeature الـzeroize في المكتبة تمسح scratch الضرب
(product/square). سلم ladder خاص فوق ضرب Montgomery في
المكتبة بدل pow المكتبة، فكل وسيط مملوك يُمسح قبل إسقاطه
ولا بقايا ladder داخل pow المكتبة. تحويل
الأس مرة واحدة والنسخ إلى `[u8; 256]` ثم المسح الفوري. Miller-Rabin في مهمة 019 يستعمل نفس السلم
بقواعد Entropy؛ لا مكتبة أولية ثانية. RUSTSEC-2026-0387 يخص
نسخًا قبل 0.7.6 ولا يمس 0.7.12؛ يثبت `cargo deny check` غياب
advisories مفتوحة عند الدمج. `bytes` و`zeroize` من قائمة قسم 1
يدخلان `mgngr-proto` لعقد الإطار والأسرار في نفس المهمة،
و`sha1` 0.11.0 من نفس القائمة يدخل معهما لحساب بصمة مفتاح
RSA الموثوق (أدنى 64 بت من SHA1 على صيغته TL العارية) عند
الإنشاء، فتطابق `resPQ` بالبصمة فقط ولا يُقبل مفتاح من السلك.

## 2026-12-29: dependencies مهمة 023 (تشفير MTProto 2.0)

دخلت `mgngr-proto` من قائمة قسم 1 فقط، بإصدارات بحث 005
المتحقق منها عند الإضافة بـ`cargo add` في 2026-12-29:
`aes` ‏0.9.4 لبلوك AES-256 تحت وضع IGE المكتوب يدويًا في
`encryption.rs`، و`sha2` ‏0.11.3 لاشتقاق msg_key وaes_key
وaes_iv، و`sha1` ‏0.11.0 لـauth_key_id، و`bytes` ‏1.12.2
لـBytes/BytesMut، و`zeroize` ‏1.9.2 لمسح المفتاح والمواد
المشتقة والنص الصريح. لا primitives مكتوبة يدويًا ولا
`getrandom` داخل proto؛ padding من `Entropy` الخارجي.

## 2026-12-31: dependency مهمة 025 (gzip_packed)

دخلت `mgngr-proto` من قائمة قسم 1 فقط: `flate2` 1.1.11
(إصدار بحث 005 المتحقق منه) لفك `gzip_packed` بطبقة واحدة
وفك متدفق يتوقف عند سقف عقد 022 قبل الحجز فوقه، في
`service.rs`. لا primitives مكتوبة يدويًا؛ `cargo deny check`
في CI يثبت الرخص وغياب advisories عند الدمج.
