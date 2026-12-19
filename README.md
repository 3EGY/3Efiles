<div dir="rtl">

<h1 align="center">3Efiles</h1>

<p align="center">
  <b>مدير ملفات سريع لا يتجمد أبدًا، بواجهة عربية كاملة.</b><br>
  تبويبات، لوحتان جنبًا إلى جنب، أرشيفات تُفتح كالمجلدات، ومعاينة فورية بضغطة <kbd>Space</kbd>.<br>
  مكتوب بلغة Rust، لنظام Windows.
</p>

<p align="center">
  <a href="https://github.com/3EGY/3Efiles/releases">التنزيلات</a> ·
  <a href="https://github.com/3EGY/3Efiles/issues">الإبلاغ عن مشكلة</a> ·
  <a href="#english">English</a>
</p>

## ما الجديد في 3Efiles

- **العربية لغة افتراضية.** الواجهة كلها معرّبة (أكثر من 3000 نص)، والبرنامج يبدأ بالعربية مباشرة.
  يمكن تغيير اللغة في أي وقت من الإعدادات › عام › اللغة.
- **دعم الكتابة من اليمين إلى اليسار.** النصوص العربية والعبرية والفارسية تُرسم بالترتيب الصحيح،
  واللغات الثلاث أصبحت متاحة في قائمة اللغات، ويختارها البرنامج تلقائيًا إذا كانت لغة Windows إحداها.
  ترتيب عناصر النافذة نفسه (الشريط الجانبي والأزرار) ما زال من اليسار إلى اليمين.
- **الاسم الجديد.** اسم البرنامج في النوافذ وصفحة «حول» وأيقونة منطقة الإعلام والمثبّت هو 3Efiles.

## ما يقدمه البرنامج

- **التصفح.** تبويبات يمكن سحبها إلى نافذة مستقلة، جلسات محفوظة، لوحتان، عروض التفاصيل والشبكة
  والقائمة والأعمدة والصور، التجميع، لوحة المعاينة، الوسوم الملونة، مشاركات الشبكة، FTP و SFTP.
- **الملفات.** تراجع وإعادة، إعادة تسمية مجمعة، أحجام المجلدات عند الطلب، خريطة استخدام القرص،
  قائمة السياق الكاملة لمستكشف Windows، والسحب والإفلات مع كل البرامج.
- **الأرشيفات.** ZIP و 7z و RAR و tar و ISO تُفتح كالمجلدات، ويمكن تعديل ZIP و 7z و tar من الداخل.
- **التحويل.** زر أيمن › تحويل: الصور والصوت والفيديو والمستندات والجداول والأرشيفات إلى صيغ أخرى.
- **البحث.** فهرس لأسماء الملفات في الأقراص، وبحث سريع (<kbd>Alt</kbd>+<kbd>Space</kbd>) عن البرامج
  والملفات والإعدادات.
- **Windows.** يمكن جعله مدير الملفات الافتراضي، بما في ذلك <kbd>Win</kbd>+<kbd>E</kbd> ونوافذ الفتح
  والحفظ في البرامج الأخرى.

## البناء من المصدر

يحتاج إلى Rust (أحدث إصدار مستقر) وأدوات Visual Studio لـ C++ مع Windows SDK:

```
cargo build --release -p rf-app
```

الملف الناتج هو `target\release\rustyfiles.exe` (اسم الملف الداخلي لم يتغير حتى لا تنكسر
أجزاء البرنامج التي تعتمد عليه؛ الاسم الظاهر للمستخدم هو 3Efiles).

## الأصل والترخيص

3Efiles مبني على [rustyfiles](https://github.com/gelenmedya/rustyfiles) من تطوير Özer Güzel (gelenmedya)،
وهو مرخّص بموجب رخصة MIT. الترخيص الأصلي محفوظ كما هو في [LICENSE](LICENSE).
وصف المشروع الأصلي كاملًا موجود في [docs/README.rustyfiles.md](docs/README.rustyfiles.md).

</div>

---

<a id="english"></a>

## English

**3Efiles** is an Arabic-first fork of [rustyfiles](https://github.com/gelenmedya/rustyfiles), a fast file
manager for Windows written in Rust. It differs from the original in these ways:

- Arabic is the default interface language, and right-to-left languages (Arabic, Hebrew, Persian) are
  offered in Settings and picked automatically when Windows uses one of them. Their text is drawn in the
  correct order. The window layout itself stays left to right.
- The program shows the name 3Efiles (windows, About page, tray icon, installer). Internal names such as
  `rustyfiles.exe`, the settings folder and the `RUSTYFILES_*` environment variables are unchanged.
- Repository, release, update and theme links point to [3EGY/3Efiles](https://github.com/3EGY/3Efiles).

The original project's full description is in [docs/README.rustyfiles.md](docs/README.rustyfiles.md).

MIT, see [LICENSE](LICENSE). Copyright of the original work: Özer Güzel (gelenmedya).
