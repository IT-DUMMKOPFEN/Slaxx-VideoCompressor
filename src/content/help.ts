// Slaxx-VideoCompressor – guide (German / English). Simple HTML.
export interface Topic { id: string; title: { de: string; en: string }; body: { de: string; en: string } }

export const HELP: Topic[] = [
  {
    id: 'start',
    title: { de: 'Erste Schritte', en: 'Getting started' },
    body: {
      de: `<ol><li><b>Videos hineinziehen</b> oder über „Videos hinzufügen“ auswählen. Es dürfen mehrere auf einmal sein.</li>
<li>Links die <b>Auflösung</b> wählen, zum Beispiel 1080p.</li>
<li>Auf <b>Komprimieren</b> klicken. Mit „Zeigen“ öffnest du danach den Ordner mit dem fertigen Video.</li></ol>
<p>Dein Original wird nie verändert oder überschrieben. Das neue Video liegt daneben und heißt zum Beispiel <code>Urlaub_1080p.mp4</code>.</p>
<p>Die Einstellungen links gelten für alle Videos in der Liste. Start, Ende und die Lage des Ausschnitts gelten für jedes Video einzeln.</p>`,
      en: `<ol><li><b>Drop videos</b> into the window or pick them with “Add videos”. You can add several at once.</li>
<li>Choose the <b>resolution</b> on the left, for example 1080p.</li>
<li>Click <b>Compress</b>. “Show” then opens the folder with the finished video.</li></ol>
<p>Your original is never changed or overwritten. The new video is saved next to it, for example as <code>Holiday_1080p.mp4</code>.</p>
<p>The settings on the left apply to every video in the list. Start, end and the position of the crop frame belong to each single video.</p>`,
    },
  },
  {
    id: 'size',
    title: { de: 'Auflösung', en: 'Resolution' },
    body: {
      de: `<table><tr><td><b>Original</b></td><td>Bildgröße bleibt, nur die Datei wird kleiner</td></tr>
<tr><td><b>4K</b></td><td>3840 × 2160</td></tr><tr><td><b>2K</b></td><td>2560 × 1440</td></tr>
<tr><td><b>1080p</b></td><td>1920 × 1080 – gut für YouTube und Insta</td></tr>
<tr><td><b>720p</b></td><td>1280 × 720 – gut zum Verschicken</td></tr><tr><td><b>480p</b></td><td>854 × 480 – sehr klein</td></tr></table>
<p>Hochkant-Videos werden erkannt: Aus 2160 × 3840 wird bei 1080p ein Video mit 1080 × 1920. Das Seitenverhältnis bleibt erhalten, und kleinere Videos werden nie vergrößert.</p>`,
      en: `<table><tr><td><b>Original</b></td><td>Picture size stays, only the file gets smaller</td></tr>
<tr><td><b>4K</b></td><td>3840 × 2160</td></tr><tr><td><b>2K</b></td><td>2560 × 1440</td></tr>
<tr><td><b>1080p</b></td><td>1920 × 1080 – good for YouTube and Insta</td></tr>
<tr><td><b>720p</b></td><td>1280 × 720 – good for sending</td></tr><tr><td><b>480p</b></td><td>854 × 480 – very small</td></tr></table>
<p>Portrait videos are recognised: at 1080p, 2160 × 3840 becomes 1080 × 1920. The aspect ratio is kept and smaller videos are never enlarged.</p>`,
    },
  },
  {
    id: 'quality',
    title: { de: 'Qualität und Größe', en: 'Quality and size' },
    body: {
      de: `<dl><dt>Beste</dt><dd>Kaum Unterschied zum Original, die Datei ist am größten.</dd>
<dt>Ausgewogen</dt><dd>Die richtige Wahl für YouTube und Insta. Diese Seiten komprimieren selbst noch einmal, deshalb sollte das Video nicht zu klein sein.</dd>
<dt>Klein</dt><dd>Zum Verschicken. In schnellen Szenen sieht man Unterschiede.</dd>
<dt>Höchstens … MB</dt><dd>Für Seiten mit Größenlimit. Das Video wird zweimal durchgerechnet, damit es sicher unter der Grenze bleibt. Bei langen Videos eine kleinere Auflösung wählen.</dd></dl>
<p>Unter <b>Vorher / Nachher</b> siehst du beide Bilder nebeneinander und bekommst eine gemessene Dateigröße. Die Angabe davor ist nur ein Schätzwert.</p>`,
      en: `<dl><dt>Best</dt><dd>Hardly any difference to the original, largest file.</dd>
<dt>Balanced</dt><dd>The right choice for YouTube and Insta. These sites compress again themselves, so the video should not be too small.</dd>
<dt>Small</dt><dd>For sending. Fast scenes show differences.</dd>
<dt>At most … MB</dt><dd>For sites with a size limit. The video is processed twice so it safely stays below the limit. Choose a smaller resolution for long videos.</dd></dl>
<p><b>Before / after</b> shows both pictures side by side and gives you a measured file size. The value shown earlier is only an estimate.</p>`,
    },
  },
  {
    id: 'format',
    title: { de: 'Format und Codec', en: 'Format and codec' },
    body: {
      de: `<p><b>Wie Original</b> behält das Format: MP4 bleibt MP4, MOV bleibt MOV. Seltene Formate wie WMV, FLV oder MPG werden zu MP4.</p>
<dl><dt>MP4</dt><dd>Funktioniert praktisch überall, die beste Wahl zum Hochladen.</dd><dt>MOV</dt><dd>Apple-Geräte und Schnittprogramme.</dd>
<dt>MKV</dt><dd>Gut für die eigene Sammlung.</dd><dt>WebM</dt><dd>Für Webseiten (VP9 und Opus), dauert deutlich länger.</dd><dt>AVI</dt><dd>Nur für alte Geräte, immer mit H.264.</dd></dl>
<p><b>H.264</b> läuft überall. <b>H.265</b> spart weiteren Platz, ist aber langsamer und wird nicht von jedem Gerät abgespielt.</p>
<p>Übernommen wird eine Tonspur, nämlich die Standard-Tonspur. Untertitel werden nicht übernommen.</p>`,
      en: `<p><b>Same as original</b> keeps the format: MP4 stays MP4, MOV stays MOV. Rare formats such as WMV, FLV or MPG become MP4.</p>
<dl><dt>MP4</dt><dd>Works practically everywhere, the best choice for uploads.</dd><dt>MOV</dt><dd>Apple devices and editing software.</dd>
<dt>MKV</dt><dd>Good for your own collection.</dd><dt>WebM</dt><dd>For websites (VP9 and Opus), takes much longer.</dd><dt>AVI</dt><dd>Only for old devices, always with H.264.</dd></dl>
<p><b>H.264</b> plays everywhere. <b>H.265</b> saves more space but is slower and not every device plays it.</p>
<p>One audio track is kept, the default one. Subtitles are not kept.</p>`,
    },
  },
  {
    id: 'edit',
    title: { de: 'Kürzen und Zuschnitt', en: 'Trim and crop' },
    body: {
      de: `<p>Wähle ein Video in der Liste. Unter dem Bild liegt die Zeitleiste:</p>
<ul><li>Die beiden <b>Griffe</b> setzen Start und Ende. Mit der Maus ziehen oder anklicken und mit den Pfeiltasten verschieben.</li>
<li>Ein Klick auf die Leiste zeigt das Bild an dieser Stelle. „Start hier“ und „Ende hier“ übernehmen die Position.</li></ul>
<p><b>Zuschnitt</b> links bringt das Video in ein anderes Seitenverhältnis: 9:16 für Reels und Shorts, 4:5 oder 1:1 für den Insta-Feed. Verschiebe den hellen Rahmen im Bild, bis der Ausschnitt passt.</p>`,
      en: `<p>Select a video in the list. The timeline is below the picture:</p>
<ul><li>The two <b>handles</b> set start and end. Drag them, or click one and move it with the arrow keys.</li>
<li>Clicking the bar shows the picture at that position. “Start here” and “End here” use it.</li></ul>
<p><b>Crop</b> on the left changes the aspect ratio: 9:16 for reels and shorts, 4:5 or 1:1 for the Insta feed. Drag the bright frame in the picture until it fits.</p>`,
    },
  },
  {
    id: 'speed',
    title: { de: 'Grafikkarte und Tempo', en: 'Graphics card and speed' },
    body: {
      de: `<p>Beim Start prüft die App, welche Hardware-Encoder auf deinem Computer wirklich laufen:</p>
<table><tr><td><b>macOS</b></td><td>VideoToolbox</td></tr><tr><td><b>Windows</b></td><td>NVIDIA NVENC, AMD AMF, Intel Quick Sync</td></tr><tr><td><b>Linux</b></td><td>NVIDIA NVENC, VAAPI (AMD, Intel)</td></tr></table>
<p>Die Grafikkarte ist viel schneller, bei gleicher Qualität wird die Datei aber etwas größer. Ohne passende Karte rechnet der Prozessor. Gibt die Grafikkarte unterwegs auf, macht der Prozessor automatisch weiter.</p>`,
      en: `<p>At start the app checks which hardware encoders really work on your computer:</p>
<table><tr><td><b>macOS</b></td><td>VideoToolbox</td></tr><tr><td><b>Windows</b></td><td>NVIDIA NVENC, AMD AMF, Intel Quick Sync</td></tr><tr><td><b>Linux</b></td><td>NVIDIA NVENC, VAAPI (AMD, Intel)</td></tr></table>
<p>The graphics card is much faster, but at the same quality the file gets slightly larger. Without a suitable card the processor does the work. If the graphics card gives up, the processor takes over automatically.</p>`,
    },
  },
  {
    id: 'faq',
    title: { de: 'Gut zu wissen', en: 'Good to know' },
    body: {
      de: `<dl><dt>Was passiert mit HDR-Videos vom Handy?</dt><dd>Sie werden in normale Farben umgerechnet, damit sie auf Webseiten nicht blass wirken.</dd>
<dt>Warum „Standort und Geräteinfos entfernen“?</dt><dd>Handys speichern im Video oft, wo es aufgenommen wurde. Das muss nicht jeder wissen.</dd>
<dt>Mein Video wird nicht kleiner.</dt><dd>Dann war es schon stark komprimiert. Wähle eine kleinere Auflösung oder die Qualität „Klein“.</dd>
<dt>Werden Videos ins Internet geschickt?</dt><dd>Nein. Alles passiert auf deinem Computer, auch ohne Internet.</dd></dl>`,
      en: `<dl><dt>What happens to HDR videos from phones?</dt><dd>They are converted to normal colours so they do not look pale on websites.</dd>
<dt>Why “Remove location and device info”?</dt><dd>Phones often store where a video was taken. Not everybody needs to know.</dd>
<dt>My video does not get smaller.</dt><dd>Then it was already strongly compressed. Choose a smaller resolution or the quality “Small”.</dd>
<dt>Are videos sent to the internet?</dt><dd>No. Everything happens on your computer, even offline.</dd></dl>`,
    },
  },
];
