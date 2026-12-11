DOKUMEN PENUGASAN KOLABORATIF _·_ MATA KULIAH TEKNOLOGI IoT 

# **Sistem IoT Terintegrasi untuk Inferensi Sensor Gas** 

Python _→_ TinyML ESP32-S3 _→_ MQTT _→_ Cloud _→_ OTA _→_ Pelaporan Statistik 



<!-- Start of picture text -->
paket OTA melalui MQTT<br>Python Firmware ESP32-S3<br>Dataset UCI<br>training Rust inferensi<br>MQTT<br>Laporan PDF Dashboard Basis data Cloud<br>gnuplot, L A TEX + server OTA + registri ingestion<br><!-- End of picture text -->

Mata Kuliah Kelas Dosen Pengampu Departemen Perguruan Tinggi Tahun Akademik Versi Dokumen 

- : Teknologi IoT, Semester 5 

- : 5A (edge, embedded, TinyML) dan 5C (cloud, OTA, pelaporan) 

- : Ahmad Radhy, S.Si., M.Si 

- : Teknik Instrumentasi 

- : Institut Teknologi Sepuluh Nopember 

- : Semester Ganjil 2026/2027 

- : 1.0 — [ISI TANGGAL TERBIT] 

**Status dokumen.** Dokumen ini adalah _panduan penugasan_ . Dokumen ini tidak melaporkan hasil training, pengujian perangkat, maupun pembangunan platform, karena pekerjaan tersebut dikerjakan mahasiswa dan belum dijalankan. Seluruh angka yang muncul sebagai contoh ditandai _ilustratif_ atau _sintetis_ . Bagian bertanda [seperti ini] wajib dilengkapi dosen sebelum dokumen dibagikan. 

# **Ringkasan Eksekutif** 

Dokumen ini adalah panduan penugasan kolaboratif antara dua kelas pada Mata Kuliah Teknologi IoT. Kedua kelas membangun satu sistem yang sama, bukan dua proyek terpisah yang digabung di akhir semester. 

- **5A** mengerjakan sisi tepi ( _edge_ ): mengunduh dan memahami tiga himpunan data sensor gas dari UCI Machine Learning Repository, melakukan pelatihan model di Python, mengubah model terlatih menjadi inferensi yang berjalan di dalam papan ESP32-S3 dengan firmware **Embedded Rust** , mengirim telemetri melalui MQTT, dan menerima pembaruan firmware **OTA** . 

- **5C** mengerjakan sisi platform: penerimaan data ( _ingestion_ ), penyimpanan, dasbor pemantauan, distribusi paket OTA, pengolahan statistik, serta pembangkitan **laporan PDF otomatis** dengan gnuplot dan L<sup>A</sup> TEX. 

Titik temu kedua kelas adalah dua kontrak teknis yang disepakati lebih awal dan tidak boleh diubah sepihak: **kontrak topik dan muatan MQTT** (Lampiran A) dan **kontrak manifes OTA** (Lampiran B). Selama kedua kontrak dipegang, masing-masing kelas dapat bekerja paralel tanpa saling menunggu, dan integrasi pada akhir semester menjadi pekerjaan verifikasi, bukan pekerjaan penyelamatan. 

#### **Yang membedakan penugasan ini dari praktikum biasa** 

Tiga hal dinilai jauh lebih ketat daripada akurasi model: 

1. **Keterlacakan.** Setiap angka pada laporan harus dapat ditelusuri ke berkas keluaran pengujian, bukan ke ingatan atau tangkapan layar. 

2. **Pencegahan kebocoran data.** Pembagian data latih dan uji harus menghormati struktur _batch_ dan waktu pada ketiga himpunan data. Pembagian acak sederhana dianggap cacat metodologis, bukan sekadar pilihan yang kurang optimal. 

3. **Reproduktibilitas.** Pihak lain harus dapat mengulang hasil Anda dari berkas yang Anda serahkan, dengan _seed_ dan versi pustaka yang tercatat. 

#### **Ketentuan format laporan yang tidak dapat dinegosiasikan** 

Laporan wajib disusun dengan L<sup>A</sup> TEX dan diserahkan sebagai PDF beserta sumber .tex-nya. **Berkas Word, DOC, dan DOCX tidak diterima sebagai laporan. PDF hasil ekspor Word juga tidak memenuhi ketentuan.** Grafik pada laporan wajib dibangkitkan dengan **gnuplot** dari berkas data hasil pengujian, bukan disalin sebagai tangkapan layar dasbor. 

**Cara membaca dokumen ini.** Bagian 1–3 berlaku untuk kedua kelas. Bagian 4–8 terutama untuk **5A** . Bagian 11–12 terutama untuk **5C** . Bagian 9, 10, 13, dan 14 adalah wilayah bersama dan **wajib dibaca kedua kelas** . Lampiran memuat kontrak teknis, matriks pengujian, templat L<sup>A</sup> TEX dan gnuplot, daftar pertanyaan pertahanan teknis, serta daftar periksa penyerahan. 

**KELAS 5A — EDGE** Dataset _·_ Python _·_ Rust _·_ ESP32-S3 _·_ MQTT _·_ OTA klien 

**KELAS 5C — PLATFORM** Ingestion _·_ Basis data _·_ Dasbor _·_ OTA server _·_ Statistik _·_ PDF 

ii 

# **Daftar Isi** 

|**Ringka**|**san Eks**|**ekutif**|**ii**|
|---|---|---|---|
|**1**<br>**Kon**|**teks, T**|**ujuan, dan Arsitektur Sistem**|**1**|
|1.1|Masal|ah yang dikerjakan . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . .<br>1|
|1.2|Tujua|n pembelajaran<br>. . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . .<br>1|
|1.3|Arsite|ktur sistem ujung ke ujung . . . . . . . . . . . . . . . . . . . . . . . . . .|. . .<br>2|
|1.4|Pemb|agian tanggung jawab dan antarmuka . . . . . . . . . . . . . . . . . . . . .|. . .<br>2|
|1.5|Atura|n pengelolaan antarmuka . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . .<br>2|
|**2**<br>**Kete**|**ntuan**|**Umum dan Aturan Integritas**|**4**|
|2.1|Keten|tuan format penyerahan . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . .<br>4|
|2.2|Atura|n integritas angka dan klaim<br>. . . . . . . . . . . . . . . . . . . . . . . . .|. . .<br>4|
||2.2.1|Cara menandai angka ilustratif . . . . . . . . . . . . . . . . . . . . . . .|. . .<br>5|
|2.3|Atura|n penggunaan alat bantu<br>. . . . . . . . . . . . . . . . . . . . . . . . . . .|. . .<br>5|
|2.4|Kolab|orasi dan batas kerja sama<br>. . . . . . . . . . . . . . . . . . . . . . . . . .|. . .<br>5|
|**3**<br>**Kete**|**ntuan**|**Administratif**|**6**|
|3.1|Identi|tas mata kuliah<br>. . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . .<br>6|
|3.2|Komp|osisi kelompok . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . .<br>6|
|3.3|Peran|gkat dan infrastruktur . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . .<br>7|
|3.4|Jadwa|l dan tenggat<br>. . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . .<br>7|
|**4**<br>**Him**|**punan**|**Data dan Sumbernya**|**8**|
|4.1|Tautan|sumber data . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . .<br>8|
|4.2|Metad|ata hasil pemeriksaan laman UCI<br>. . . . . . . . . . . . . . . . . . . . . .|. . .<br>8|
||4.2.1|D1 — Gas Sensor Array Under Flow Modulation . . . . . . . . . . . . .|. . .<br>8|
||4.2.2|D2 — Gas Sensor Array Drift Dataset at Different Concentrations . . . .|. . .<br>9|
||4.2.3|D3 — Gas Sensor Array Under Dynamic Gas Mixtures . . . . . . . . . .|. . .<br>9|
|4.3|Kartu|data yang wajib dibuat . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . .<br>9|
|**5**<br>**Kela**|**s 5A —**|**Alur Pelatihan Python**|**12**|
|5.1|Gamb|aran alur<br>. . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . .<br>12|
|5.2|Tiga t|ugas pemodelan . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . .<br>12|
|5.3|Rincia|n tahapan . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . .<br>12|
||5.3.1|Pembacaan data dan verifikasi . . . . . . . . . . . . . . . . . . . . . . .|. . .<br>13|
||5.3.2|Pra-pemrosesan . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . .<br>13|
||5.3.3|Pelatihan . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . .<br>13|
||5.3.4|Pelaporan metrik . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . .<br>14|
|**6**<br>**Kela**|**s 5A —**|**Pembagian Data dan Pencegahan Kebocoran**|**15**|



iii 

DAFTAR ISI 

|6.1|Apa yang dimaksud kebocoran data<br>. . . . . . . . . . . . . . . . . . .|. . . . . . . .<br>15|
|---|---|---|
|6.2|Protokol pembagian per himpunan data<br>. . . . . . . . . . . . . . . . .|. . . . . . . .<br>15|
||6.2.1<br>D1 — GroupKFold menurut batch harian . . . . . . . . . . . .|. . . . . . . .<br>15|
||6.2.2<br>D2 — Leave-One-Batch-Out arah maju . . . . . . . . . . . . .|. . . . . . . .<br>16|
||6.2.3<br>D3 — Blok waktu dengan jeda . . . . . . . . . . . . . . . . . .|. . . . . . . .<br>16|
|6.3|Validasi silang bersarang . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . .<br>17|
|6.4|Manifes himpunan uji yang dibekukan . . . . . . . . . . . . . . . . . .|. . . . . . . .<br>17|
|**7**<br>**Kela**|**s 5A — Firmware Rust dan Inferensi di Papan**|**18**|
|7.1|Dua jalur Rust yang sah . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . .<br>18|
|7.2|Struktur firmware . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . .<br>18|
|7.3|Dari model Python ke inferensi di papan . . . . . . . . . . . . . . . . .|. . . . . . . .<br>19|
||7.3.1<br>Kuantisasi dan anggaran memori . . . . . . . . . . . . . . . . .|. . . . . . . .<br>19|
|7.4|Vektor uji acuan . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . .<br>20|
|7.5|Pengukuran waktu inferensi<br>. . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . .<br>20|
|**8**<br>**Kela**|**s 5A — Pemutaran Ulang Data dan Akuisisi Langsung**|**22**|
|8.1|Mengapa dua mode diperlukan . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . .<br>22|
|8.2|Modereplay . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . .<br>22|
|8.3|Modelive . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . .<br>23|
|8.4|Diagram alur kedua mode . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . .<br>23|
|**9**<br>**Bers**|**ama — Kontrak Komunikasi MQTT**|**25**|
|9.1|Ruang nama topik . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . .<br>25|
|9.2|Aturan rancangan yang mengikat . . . . . . . . . . . . . . . . . . . . .|. . . . . . . .<br>25|
|9.3|Tingkat mutu layanan dan penanganan duplikat . . . . . . . . . . . . .|. . . . . . . .<br>26|
|9.4|Keadaan daring dan pesan wasiat . . . . . . . . . . . . . . . . . . . . .|. . . . . . . .<br>26|
|9.5|Keamanan transport dan pembatasan hak akses<br>. . . . . . . . . . . . .|. . . . . . . .<br>27|
|**10 Bers**|**ama — Pembaruan Firmware OTA**|**28**|
|10.1|Prinsip rancangan . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . .<br>28|
|10.2|Mesin keadaan klien OTA . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . .<br>28|
|10.3|Pembagian pekerjaan OTA . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . .<br>28|
|10.4|Pengujian yang wajib dibuktikan . . . . . . . . . . . . . . . . . . . . .|. . . . . . . .<br>30|
|**11 Kela**|**s 5C — Platform Cloud**|**31**|
|11.1|Gambaran alur platform . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . .<br>31|
|11.2|Penerimaan data . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . .<br>31|
|11.3|Penyimpanan . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . .<br>32|
|11.4|Dasbor pemantauan . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . .<br>32|
|11.5|Pencegahan penyuntikan templat . . . . . . . . . . . . . . . . . . . . .|. . . . . . . .<br>32|
|**12 Kela**|**s 5C — Statistik dan Laporan PDF Otomatis**|**34**|
|12.1|Alur pembangkitan laporan . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . .<br>34|



Teknologi IoT 5A & 5C 

iv 

DAFTAR ISI 

|12.2|Statistik yang wajib dihitung . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>34|
|---|---|---|
|12.3|Grafik dengan gnuplot<br>. . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>35|
|12.4|Penyisipan angka ke L<sup>A</sup>TEX . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>35|
|12.5|Reproduktibilitas laporan . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>36|
|**13 Bers**|**ama — Kriteria Penerimaan dan Uji Integrasi**|**37**|
|13.1|Definisi selesai<br>. . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>37|
|13.2|Kriteria penerimaan per kelas . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>37|
|13.3|Uji integrasi ujung ke ujung . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>38|
|**14 Bers**|**ama — Milestone dan Linimasa**|**39**|
|14.1|Linimasa delapan milestone<br>. . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>39|
|14.2|Rincian setiap milestone<br>. . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>39|
|14.3|Aturan ketika satu milestone tidak tercapai . . . . . . . . . . . . . . . . .|. . . . . . .<br>41|
|**15 Kelu**|**aran yang Diserahkan**|**42**|
|15.1|Struktur arsip penyerahan . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>42|
||15.1.1 Kelas 5A . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>42|
||15.1.2 Kelas 5C<br>. . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>42|
|15.2|Isi berkas README<br>. . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>43|
|15.3|Peta keluaran per milestone . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>43|
|**16 Rub**|**rik Penilaian**|**45**|
|16.1|Komponen penilaian Kelas 5A . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>45|
|16.2|Komponen penilaian Kelas 5C . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>46|
|16.3|Komponen bersama . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>47|
|16.4|Pengurangan nilai . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>48|
|**17 Kea**|**manan, Kredensial, dan Integritas Teknis**|**49**|
|17.1|Penanganan kredensial . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>49|
|17.2|Pengamanan jalur OTA . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>49|
|17.3|Integritas berkas . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>50|
|17.4|Perlindungan platform terhadap masukan tidak terpercaya . . . . . . . . .|. . . . . . .<br>50|
|17.5|Pernyataan integritas pada laporan akhir . . . . . . . . . . . . . . . . . .|. . . . . . .<br>50|
|**A Kon**|**trak Topik dan Muatan MQTT**|**52**|
|A.1|Pola topik . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>52|
|A.2|Medan muatan bersama . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>52|
|A.3|Muatan per topik<br>. . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>52|
||A.3.1<br>telemetry/inference . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>53|
||A.3.2<br>telemetry/raw . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>53|
||A.3.3<br>telemetry/health<br>. . . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>54|
||A.3.4<br>event/alarm<br>. . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>54|
||A.3.5<br>state/online. . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . .<br>54|



Teknologi IoT 5A & 5C 

v 

DAFTAR ISI 

||A.4|Aturan validasi di sisi platform . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>54|
|---|---|---|---|
||A.5|Riwayat versi kontrak . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>55|
|**B**|**Kon**|**trak Manifes dan Protokol OTA**|**56**|
||B.1|Manifes OTA . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>56|
||B.2|Muatan potongan . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>57|
||B.3|Muatan status dan konfirmasi . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>57|
||B.4|Uji mandiri setelah boot . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>57|
||B.5|Tata letak slot . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>58|
||B.6|Riwayat versi kontrak . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>58|
|**C **|**Mat**|**riks Pengujian**|**59**|
||C.1|Pengujian Kelas 5A . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>59|
||C.2|Pengujian Kelas 5C . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>60|
||C.3|Pengujian integrasi bersama<br>. . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>62|
|**D **|**Tem**|**plat Laporan dan gnuplot**|**63**|
||D.1|Templat laporan mahasiswa . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>63|
|||D.1.1<br>Cara menyisipkan gambar gnuplot . . . . . . . . . . . . . . .|. . . . . . . . .<br>64|
||D.2|Templat gnuplot . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>64|
|||D.2.1<br>Berkas pengaturan bersama<br>. . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>64|
|||D.2.2<br>Gambar 1 — metrik per lipatan<br>. . . . . . . . . . . . . . . .|. . . . . . . . .<br>64|
|||D.2.3<br>Gambar 2 — distribusi kumulatif kelatenan . . . . . . . . . .|. . . . . . . . .<br>65|
|||D.2.4<br>Gambar 3 — diagram waktu kampanye OTA<br>. . . . . . . . .|. . . . . . . . .<br>65|
||D.3|Templat laporan otomatis Kelas 5C . . . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>66|
||D.4|Skrip penjalan rantai laporan . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>66|
|**E**|**Pert**|**anyaan Pertahanan Teknis**|**68**|
||E.1|Pertanyaan untuk Kelas 5A . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>68|
|||E.1.1<br>Data dan pembagiannya<br>. . . . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>68|
|||E.1.2<br>Pemodelan<br>. . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>68|
|||E.1.3<br>Inferensi di papan . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>69|
|||E.1.4<br>Firmware, MQTT, dan OTA . . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>69|
||E.2|Pertanyaan untuk Kelas 5C . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>69|
|||E.2.1<br>Penerimaan dan penyimpanan . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>69|
|||E.2.2<br>Dasbor dan OTA . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>69|
|||E.2.3<br>Statistik dan laporan . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>70|
||E.3|Pertanyaan bersama . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>70|
|**F**|**Daft**|**ar Periksa Penyerahan**|**71**|
||F.1|Daftar periksa bersama . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>71|
||F.2|Daftar periksa keamanan . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>71|
||F.3|Daftar periksa khusus Kelas 5A . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . .<br>71|



Teknologi IoT 5A & 5C 

vi 

DAFTAR ISI 

|F.4|Daftar periksa khusus Kelas 5C . . . . . . . . . . . . . . . . .|. . . . . . . . . . . . .<br>71|
|---|---|---|
|F.5|Pemeriksaan akhir kompilasi laporan . . . . . . . . . . . . . .|. . . . . . . . . . . . .<br>71|
|**Daftar**|**Pustaka**|**75**|



Teknologi IoT 5A & 5C 

vii 

# **Daftar Gambar** 

|1.1|Arsitektur sistem ujung ke ujung 5A–5C . . . . . . . . . . . . . .|. . . . . . . . . . .<br>2|
|---|---|---|
|5.1|Alur pelatihan Python dan gerbang mutunya . . . . . . . . . . . .|. . . . . . . . . . .<br>12|
|6.1|Protokol pembagian data per himpunan data . . . . . . . . . . . .|. . . . . . . . . . .<br>16|
|6.2|Validasi silang bersarang . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . . . .<br>17|
|7.1|Struktur modul firmware . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . . . .<br>18|
|8.1|Alur mode replay dan mode live<br>. . . . . . . . . . . . . . . . . .|. . . . . . . . . . .<br>23|
|9.1|Ruang nama topik MQTT . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . . . .<br>25|
|10.1|Mesin keadaan klien OTA . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . . . .<br>29|
|11.1|Alur data platform 5C . . . . . . . . . . . . . . . . . . . . . . . .|. . . . . . . . . . .<br>31|
|12.1|Alur pembangkitan laporan PDF otomatis . . . . . . . . . . . . .|. . . . . . . . . . .<br>34|
|13.1|Urutan uji integrasi ujung ke ujung . . . . . . . . . . . . . . . . .|. . . . . . . . . . .<br>38|
|14.1|Linimasa delapan milestone<br>. . . . . . . . . . . . . . . . . . . .|. . . . . . . . . . .<br>39|
|B.1|Tata letak slot firmware A/B<br>. . . . . . . . . . . . . . . . . . . .|. . . . . . . . . . .<br>58|



viii 

# **Daftar Tabel** 

|1.1|Pembagian tanggung jawab antarkelas . . . . . . . . . . . . . . . . . . . . .|. . . . .<br>3|
|---|---|---|
|4.1|Tautan resmi ketiga himpunan data . . . . . . . . . . . . . . . . . . . . . . .|. . . . .<br>8|
|4.2|Metadata ketiga himpunan data . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . .<br>10|
|4.3|Pengelompokan_batch_dan rentang konsentrasi pada D2 . . . . . . . . . . . .|. . . . .<br>10|
|5.1|Tiga tugas pemodelan pada Kelas 5A . . . . . . . . . . . . . . . . . . . . . .|. . . . .<br>13|
|5.2|Metrik wajib menurut jenis tugas . . . . . . . . . . . . . . . . . . . . . . . .|. . . . .<br>14|
|6.1|Bentuk kebocoran yang relevan dan cara mencegahnya . . . . . . . . . . . .|. . . . .<br>15|
|7.1|Perbandingan dua jalur Rust untuk ESP32-S3 . . . . . . . . . . . . . . . . .|. . . . .<br>18|
|7.2|Format pelaporan dampak kuantisasi . . . . . . . . . . . . . . . . . . . . . .|. . . . .<br>20|
|8.1|Dua mode operasi perangkat . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . .<br>22|
|9.1|Pilihan QoS per jenis topik dan konsekuensinya . . . . . . . . . . . . . . . .|. . . . .<br>26|
|10.1|Skenario OTA yang wajib diuji dan bukti yang diminta . . . . . . . . . . . .|. . . . .<br>30|
|12.1|Statistik wajib pada laporan otomatis . . . . . . . . . . . . . . . . . . . . . .|. . . . .<br>34|
|15.1|Keluaran minimum yang diserahkan pada setiap milestone . . . . . . . . . .|. . . . .<br>43|
|16.1|Rubrik Kelas 5A<br>. . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . .<br>45|
|16.2|Rubrik Kelas 5C . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . .<br>46|
|16.3|Komponen penilaian bersama kedua kelas . . . . . . . . . . . . . . . . . . .|. . . . .<br>47|
|17.1|Berkas yang wajib memiliki hash SHA-256 . . . . . . . . . . . . . . . . . .|. . . . .<br>50|
|A.1|Komponen pola topik . . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . .<br>52|
|A.2|Daftar topik lengkap<br>. . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . .<br>52|
|A.3|Medan wajib pada setiap muatan . . . . . . . . . . . . . . . . . . . . . . . .|. . . . .<br>53|
|B.1|Medan manifes dan pemeriksaannya di sisi perangkat . . . . . . . . . . . . .|. . . . .<br>56|
|B.2|Nilai medanstatedanalasanyang diizinkan . . . . . . . . . . . . . . .|. . . . .<br>58|
|C.1|Matriks pengujian Kelas 5A<br>. . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . .<br>59|
|C.2|Matriks pengujian Kelas 5C<br>. . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . .<br>60|
|C.3|Matriks pengujian integrasi . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . .<br>62|
|F.1|Daftar periksa yang berlaku untuk kedua kelas . . . . . . . . . . . . . . . . .|. . . . .<br>71|
|F.2|Daftar periksa keamanan, wajib dijalankan sebelum mengemas arsip . . . . .|. . . . .<br>72|
|F.3|Daftar periksa Kelas 5A . . . . . . . . . . . . . . . . . . . . . . . . . . . . .|. . . . .<br>72|



ix 

DAFTAR TABEL 

F.4 Daftar periksa Kelas 5C . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . . 73 

Teknologi IoT 5A & 5C 

x 

## **BAGIAN 1** 

# **Konteks, Tujuan, dan Arsitektur Sistem** 

## **1.1 Masalah yang dikerjakan** 

Sensor gas semikonduktor logam oksida murah, kecil, dan mudah dirangkai, tetapi keluarannya tidak bersih. Respons satu sensor tidak selektif terhadap satu gas, kecepatan responsnya lambat dibanding laju perubahan konsentrasi di lingkungan nyata, dan karakteristiknya bergeser seiring waktu. Tiga persoalan itulah yang menjadi tema tiga himpunan data yang dipakai dalam penugasan ini. 

- **Selektivitas** Satu sensor merespons banyak gas. Jalan keluarnya adalah memakai larik sensor dan mengenali pola, bukan membaca satu kanal. Modulasi laju aliran gas memperkaya pola yang dihasilkan larik tersebut [1]. 

- **Pergeseran** Karakteristik sensor berubah dalam skala bulan sampai tahun, sehingga model yang dilatih pada data bulan pertama menurun kinerjanya pada bulan ke-36 [2]. Jumlah eksperimen kalibrasi ulang yang diperlukan dapat ditekan [3]. 

- **Dinamika** Pada pemantauan kontinu, konsentrasi berubah lebih cepat daripada waktu respons sensor, sehingga pembacaan sesaat menyesatkan dan informasi justru terletak pada bentuk transiennya [4]. 

#### **Batas klaim dalam penugasan ini** 

Keempat artikel di atas menjadi rujukan _latar persoalan_ dan sumber himpunan data. Penugasan ini **tidak** meminta Anda mereproduksi hasil artikel tersebut, dan **tidak** mengklaim bahwa metode yang Anda bangun akan mencapai kinerja yang dilaporkan di sana. Perbandingan langsung tidak sah kecuali Anda memakai protokol pembagian data yang identik, dan protokol itu harus Anda nyatakan eksplisit bila Anda memang hendak membandingkan. 

## **1.2 Tujuan pembelajaran** 

Setelah menyelesaikan penugasan ini, mahasiswa diharapkan mampu: 

- **T1.** Menyiapkan himpunan data sensor nyata beserta metadatanya, dan menetapkan pembagian data yang menghormati struktur _batch_ , kelompok, dan waktu di dalamnya. 

- **T2.** Melatih serta mengevaluasi model klasifikasi dan regresi di Python dengan validasi yang bebas kebocoran data, serta melaporkan metrik yang sesuai untuk kelas yang tidak berimbang. 

- **T3.** Mengubah model terlatih menjadi representasi yang dapat dijalankan pada mikrokontroler dengan memori terbatas, lalu mengukur selisih keluaran antara Python dan perangkat. 

- **T4.** Menulis firmware _embedded_ dalam Rust yang membaca sensor, menjalankan inferensi, dan berkomunikasi melalui MQTT. 

- **T5.** Merancang kontrak komunikasi dan prosedur pembaruan firmware OTA yang aman terhadap kegagalan, lengkap dengan mekanisme verifikasi dan _rollback_ . 

- **T6.** Membangun platform penerimaan data, penyimpanan, pemantauan, dan distribusi OTA, serta mengolah statistiknya. 

- **T7.** Membangkitkan laporan PDF secara otomatis dari data yang tersimpan, dengan grafik gnuplot dan tata letak L<sup>A</sup> TEX. 

- **T8.** Menyusun dokumentasi teknis yang setiap angkanya dapat ditelusuri ke berkas keluaran pengujian. 

1 

BAGIAN 1. KONTEKS, TUJUAN, DAN ARSITEKTUR SISTEM 

## **1.3 Arsitektur sistem ujung ke ujung** 

Gambar 1.1 memperlihatkan seluruh sistem. Garis utuh adalah aliran data telemetri dari perangkat ke platform; garis putus-putus adalah aliran balik berupa perintah dan paket firmware. Blok berlatar biru adalah tanggung jawab **5A** , blok berlatar ungu tanggung jawab **5C** , dan blok bergaris ganda adalah _kontrak bersama_ yang hanya boleh diubah melalui kesepakatan kedua kelas. 



<!-- Start of picture text -->
UCI Machine<br>Learning Pra-pemrosesan Pelatihan Python Kuantisasi Firmware Rust ESP32-S3<br>Repository normalisasi, filter validasi silang ekspor bobot ke Rust esp-hal / ESP-IDF akuisisi + inferensi<br>3 himpunan data<br>potongan<br>biner + hash telemetri OTA<br>serverRegistriOTA+ manifes Broker MQTT<br>kontrak topik<br>versi, SHA-256, slot<br>status OTA langganan<br>Laporan PDF Statistik Dasbor Basis data Ingestion<br>gnuplot + L A TEX agregasi, uji status, alarm, OTA telemetri + kejadian validasi, deduplikasi<br>Tanggung jawab Kelas 5A Kontrak bersama: perubahan harus disepakati kedua kelas<br>Tanggung jawab Kelas 5C Aliran data telemetri Aliran balik: firmware dan perintah<br><!-- End of picture text -->

**Gambar 1.1.** Arsitektur sistem ujung ke ujung. Kelas 5A membangun rantai dari himpunan data sampai inferensi di papan; Kelas 5C membangun platform dari penerimaan data sampai laporan PDF. Broker MQTT beserta kontrak topiknya adalah satu-satunya titik kopling, sehingga kedua kelas dapat bekerja paralel. 

## **1.4 Pembagian tanggung jawab dan antarmuka** 

Tabel 1.1 memakai pola RACI yang disederhanakan: **P** berarti pelaksana, **V** berarti pemverifikasi, dan tanda hubung berarti tidak terlibat. Pekerjaan yang ditandai **P** pada kedua kelas adalah pekerjaan bersama dan harus dijadwalkan pada sesi integrasi. 

## **1.5 Aturan pengelolaan antarmuka** 

#### **Kontrak dibekukan sebelum implementasi dimulai** 

Kontrak MQTT dan kontrak manifes OTA harus disepakati dan dibekukan pada Milestone M2 (lihat Bagian 14). Setelah dibekukan: 

- Perubahan apa pun pada nama topik, nama medan, satuan, atau tipe data memerlukan **usulan perubahan tertulis** yang disetujui perwakilan kedua kelas dan dicatat dalam riwayat versi kontrak. 

- Versi kontrak dibawa di dalam muatan pada medan schema_version. Penerima wajib menolak muatan dengan versi yang tidak dikenal, dan penolakan itu wajib tercatat, bukan diabaikan diam-diam. 

- Perangkat yang masih memakai versi lama harus tetap dapat diterima selama masa transisi yang disebutkan dalam usulan perubahan. 

Agar kedua kelas tidak saling menunggu, masing-masing wajib menyediakan _tiruan_ ( _stub_ ) dari pihak lain pada minggu-minggu awal: 

Teknologi IoT 5A & 5C 

2 

1.5. ATURAN PENGELOLAAN ANTARMUKA 

**Tabel 1.1.** Pembagian tanggung jawab antarkelas 

|**Pekerjaan**|**5A**|**5C**|**Keluaran bersama**|
|---|---|---|---|
|Penyiapan dan dokumentasi himpunan data|P|–|Kartu data|
|Pelatihan dan validasi model|P|–|Berkas metrik|
|Kuantisasi dan ekspor bobot|P|–|Berkas bobot + hash|
|Firmware Rust dan inferensi di papan|P|–|Biner + hash|
|Kontrak topik dan muatan MQTT|P|P|Lampiran A disepakati|
|Klien MQTT pada perangkat|P|V|Catatan uji publikasi|
|Penerimaan, validasi skema, deduplikasi|–|P|Laporan penolakan muatan|
|Penyimpanan dan kueri|–|P|Skema basis data|
|Dasbor pemantauan dan alarm|–|P|Tangkapan + definisi alarm|
|Kontrak manifes OTA|P|P|Lampiran B disepakati|
|Klien OTA pada perangkat|P|V|Log transisi keadaan|
|Registri dan distribusi paket OTA|–|P|Riwayat versi|
|Statistik dan pengujian hipotesis|–|P|Berkas hasil uji|
|Pembangkit laporan PDF otomatis|–|P|PDF + sumber.tex|
|Uji integrasi ujung ke ujung|P|P|Matriks Lampiran C terisi|



- **5A** menyediakan **penerbit tiruan** berupa skrip Python yang menerbitkan muatan sesuai kontrak dengan data sintetis berlabel jelas, sehingga 5C dapat menguji penerimaan data sebelum papan siap. 

- **5C** menyediakan **broker uji** beserta pelanggan pencatat dan satu paket OTA tiruan, sehingga 5A dapat menguji klien MQTT dan klien OTA sebelum platform lengkap berdiri. 

#### **Penandaan data tiruan** 

Setiap muatan yang berasal dari penerbit tiruan wajib memuat "synthetic": true. Platform 5C wajib menyimpan medan itu dan mengecualikan data bertanda tersebut dari seluruh statistik laporan akhir. Kehilangan penanda ini membuat laporan akhir mencampur data sintetis dengan hasil pengukuran, dan itu dinilai sebagai kesalahan integritas data, bukan bug biasa. 

Teknologi IoT 5A & 5C 

3 

## **BAGIAN 2** 

# **Ketentuan Umum dan Aturan Integritas** 

## **2.1 Ketentuan format penyerahan** 

#### **Format laporan** 

- **F1.** Laporan disusun dengan L<sup>A</sup> TEX. Yang diserahkan adalah PDF hasil kompilasi **beserta** seluruh sumber .tex, .bib, berkas data, dan skrip gnuplot yang dipakai membangunnya. 

- **F2. Berkas Word, DOC, dan DOCX tidak diterima sebagai laporan. PDF hasil ekspor Word juga tidak memenuhi ketentuan.** Berkas semacam itu dikembalikan tanpa dinilai. 

- **F3.** Seluruh grafik pada laporan dibangkitkan dengan **gnuplot** dari berkas data hasil pengujian. Tangkapan layar dasbor tidak diterima sebagai grafik hasil, dan hanya boleh muncul di lampiran sebagai bukti antarmuka. 

- **F4.** PDF harus dapat dikompilasi ulang oleh penilai dari sumber yang diserahkan, dengan satu perintah yang tercantum di berkas README. Bila kompilasi gagal di komputer penilai, laporan dianggap belum lengkap. 

- **F5.** Berkas diserahkan dalam satu arsip dengan struktur yang ditentukan pada Bagian 15. 

#### **Mengapa gnuplot dan L**<sup>**A**</sup> **TEX diwajibkan** 

Alasannya bukan selera. Grafik yang dibangkitkan dari berkas data dapat diperiksa kembali: penilai dapat membuka berkas datanya dan memastikan bahwa kurva pada laporan benar-benar berasal dari sana. Tangkapan layar tidak dapat diperiksa demikian. Rantai gnuplot _→_ L<sup>A</sup> TEX juga dapat dijalankan ulang tanpa campur tangan manusia, dan itulah prasyarat laporan otomatis yang dibangun Kelas 5C pada Bagian 12. 

## **2.2 Aturan integritas angka dan klaim** 

#### **Aturan yang pelanggarannya berakibat pada nilai** 

- **I1. Angka kinerja hanya boleh berasal dari pengujian yang tercatat.** Setiap angka pada laporan wajib menyebut berkas keluaran sumbernya (nama berkas dan, bila relevan, baris atau kunci di dalamnya). 

- **I2. Contoh data wajib diberi label ilustratif atau sintetis.** Angka yang dipakai hanya untuk memperagakan format muatan atau tata letak tabel tidak boleh tampil seolah hasil pengukuran. 

- **I3. Jangan menyatakan bahwa pelatihan, pengujian perangkat, ataupun pembangunan platform telah dilakukan apabila pekerjaan itu belum dijalankan.** Pekerjaan yang belum dikerjakan dilaporkan sebagai rencana, dengan status terbuka. 

- **I4.** Jangan mengarang referensi, data, kuartil jurnal, maupun spesifikasi perangkat. Angka spesifikasi papan dan sensor dirujuk ke lembar data resmi, bukan dituliskan dari ingatan. 

- **I5.** Jangan mengarang sumber atau kemampuan pustaka. Bila sebuah pustaka tidak menyediakan fungsi yang Anda butuhkan, laporkan keterbatasannya dan jalan keluar yang Anda ambil. 

- **I6.** Pernyataan teknis yang tidak dapat diverifikasi ditandai eksplisit sebagai **[PERLU VERIFIKASI]** , lengkap dengan alasan mengapa verifikasi belum dapat dilakukan. 

- **I7.** Jangan menyertakan kredensial, kata sandi, token, maupun kunci privat di dalam laporan, 

4 

2.3. ATURAN PENGGUNAAN ALAT BANTU 

sumber program, riwayat _commit_ , maupun tangkapan layar. Lihat Bagian 17. 

### **2.2.1 Cara menandai angka ilustratif** 

Gunakan salah satu dari dua bentuk berikut, dan konsisten di seluruh laporan: 

|**Bentuk**|**Kapan dipakai**|
|---|---|
|(ilustratif)pada keterangan tabel|Angka dibuat untuk memperagakan format, bukan hasil pen-|
|atau gambar|gukuran.|
|(sintetis) pada keterangan dan|Angka dibangkitkan oleh pembangkit data, misalnya untuk uji|
|pada medansyntheticdi muatan|beban atau uji penerbit tiruan.|



#### **Contoh pelanggaran yang sering terjadi** 

Menulis “akurasi model mencapai 94,2%” pada laporan kemajuan, padahal yang dijalankan baru satu kali pelatihan percobaan tanpa pembagian data yang sah. Yang benar: menyebut angka itu sebagai hasil satu kali percobaan awal, menyebut berkas keluarannya, dan menyatakan bahwa protokol validasi final belum dijalankan. 

## **2.3 Aturan penggunaan alat bantu** 

- Penggunaan pustaka pihak ketiga diperbolehkan dan dianjurkan, dengan syarat versinya dicatat pada berkas _lock_ atau daftar dependensi yang diserahkan. 

- Penggunaan alat bantu pembangkit kode diperbolehkan, dengan syarat mahasiswa dapat menjelaskan setiap baris yang diserahkan pada sesi pertahanan teknis (Lampiran E). Ketidakmampuan menjelaskan kode sendiri dinilai sama dengan tidak mengerjakan bagian tersebut. 

- **Edge Impulse dan layanan pelatihan terkelola lainnya tidak dijadikan layanan pelatihan wajib** , karena skema penugasan ini memakai Python sebagai jalur pelatihan utama. Mahasiswa boleh memakainya sebagai pembanding, asalkan jalur Python tetap menjadi jalur yang dilaporkan dan dipertahankan. 

- Perangkat keras dan layanan yang menimbulkan biaya harus disetujui terlebih dahulu. Tidak ada bagian penilaian yang mengharuskan mahasiswa membayar layanan berbayar. 

## **2.4 Kolaborasi dan batas kerja sama** 

- Kerja sama _antarkelas_ adalah inti penugasan ini dan dinilai. 

- Kerja sama _antarkelompok di dalam satu kelas_ diperbolehkan pada tingkat diskusi rancangan dan penelusuran galat, tetapi kode dan laporan harus dihasilkan masing-masing kelompok. 

- Kode yang diambil dari sumber luar wajib disebutkan asalnya pada komentar di berkas yang bersangkutan beserta tautan dan lisensinya. 

- Penyalinan laporan antarkelompok, dengan atau tanpa perubahan kata, diperlakukan sebagai pelanggaran akademik dan diteruskan sesuai aturan departemen. 

Teknologi IoT 5A & 5C 

5 

## **BAGIAN 3** 

# **Ketentuan Administratif** 

#### **Bagian ini wajib dilengkapi dosen sebelum dibagikan** 

Seluruh nilai bertanda [seperti ini] sengaja dibiarkan kosong. Angka jumlah kelompok, jumlah papan, spesifikasi perangkat, dan tenggat **tidak** diambil dari skema penugasan terdahulu, karena pengambilan otomatis semacam itu pernah menghasilkan jadwal yang tidak sesuai kondisi semester berjalan. 

## **3.1 Identitas mata kuliah** 

|**Butir**|**Isi**|
|---|---|
|Mata kuliah|Teknologi IoT|
|Semester|5|
|Kelas yang terlibat|5A dan 5C|
|Dosen pengampu|Ahmad Radhy, S.Si., M.Si|
|Departemen|Teknik Instrumentasi|
|Perguruan tinggi|Institut Teknologi Sepuluh Nopember|
|Tahun akademik|Semester Ganjil 2026/2027|
|Bobot penugasan|[ISI BOBOT TERHADAP NILAI AKHIR]|
|Sifat penugasan|Kelompok, kolaboratif antarkelas|



## **3.2 Komposisi kelompok** 

|**Butir**|**Kelas 5A**|**Kelas 5C**|
|---|---|---|
|Jumlah mahasiswa|[ISI]|[ISI]|
|Jumlah kelompok|[ISI]|[ISI]|
|Anggota per kelompok|[ISI]|[ISI]|
|Kelompok pasangan lintas kelas|[ISI PEMETAAN]|[ISI PEMETAAN]|
|Perwakilan kontrak|[ISI NAMA]|[ISI NAMA]|



#### **Pemetaan kelompok lintas kelas** 

Setiap kelompok 5A dipasangkan dengan satu atau lebih kelompok 5C. Pemetaan ini menentukan siapa yang wajib hadir pada sesi integrasi dan siapa yang bertanggung jawab atas satu berkas kontrak bersama. Bila jumlah kelompok kedua kelas tidak sama, satu kelompok 5C dapat melayani beberapa kelompok 5A, dengan syarat setiap perangkat memiliki device_id yang unik dan terdaftar. 

6 

3.3. PERANGKAT DAN INFRASTRUKTUR 

## **3.3 Perangkat dan infrastruktur** 

|**Butir**|**Isi**||
|---|---|---|
|Jumlah papan ESP32-S3 tersedia|[ISI|JUMLAH]|
|Varian papan dan modul|[ISI <br>PSRAM|VARIAN, mis.<br>modul, ukuran flash,<br>]|
|Sensor gas yang dipakai|[ISI|TIPE DAN JUMLAH]|
|Pengubah analog ke digital|[ISI,<br>terte|mis.<br>ADS1115 pada alamat I2C<br>ntu]|
|Server platform|[ISI|SPESIFIKASI DAN LOKASI]|
|Broker MQTT|[ISI|ALAMAT, PORT, MODE TLS]|
|Jaringan laboratorium|[ISI|SSID DAN KEBIJAKAN AKSES]|
|Kuota penyimpanan per kelompok|[ISI]||



#### **Spesifikasi perangkat tidak dituliskan di dokumen ini** 

Angka ukuran flash, ukuran RAM, jumlah kanal ADC, resolusi ADC, dan batas arus **tidak** dicantumkan di sini. Angka tersebut berbeda antarvarian modul dan berubah antarrevisi lembar data. Mahasiswa wajib mengambilnya dari lembar data resmi papan yang benar-benar dipegang, lalu mencatat tanggal unduh dan nomor revisi lembar data pada laporan. Rujukan dokumentasi resmi ada pada [5–8]. 

## **3.4 Jadwal dan tenggat** 

|**Kode**|**Milestone**|**Tenggat**|**Bentuk penyerahan**|
|---|---|---|---|
|M1|Penyiapan data dan lingkungan|[ISI]|Kartu data +_repo_awal|
|M2|Pembekuan kontrak MQTT dan OTA|[ISI]|Dokumen kontrak v1.0|
|M3|Model terlatih dan tervalidasi|[ISI]|Berkas metrik + model|
|M4|Inferensi berjalan di papan|[ISI]|Log perbandingan keluaran|
|M5|Telemetri MQTT ujung ke ujung|[ISI]|Rekaman sesi + data tersimpan|
|M6|OTA berhasil, termasuk_rollback_|[ISI]|Log transisi keadaan|
|M7|Laporan PDF otomatis berjalan|[ISI]|PDF + sumber + skrip|
|M8|Integrasi, pertahanan teknis, dan laporan<br>akhir|[ISI]|Arsip lengkap|



Rincian isi setiap milestone ada pada Bagian 14, dan daftar keluaran per milestone ada pada Bagian 15. 

|**Butir jadwal lain**|**Isi**|||
|---|---|---|---|
|Sesi integrasi lintas kelas|[ISI|TANGGAL DAN|RUANG]|
|Sesi pertahanan teknis|[ISI|TANGGAL DAN|DURASI PER KELOMPOK]|
|Kebijakan keterlambatan|[ISI]|||
|Kanal komunikasi resmi|[ISI]|||
|Alamat penyerahan|[ISI]|||



Teknologi IoT 5A & 5C 

7 

## **BAGIAN 4** 

# **Himpunan Data dan Sumbernya** 

## **4.1 Tautan sumber data** 

Tiga himpunan data berikut adalah satu-satunya sumber data pelatihan yang dipakai dalam penugasan ini. Ketiganya diunduh dari UCI Machine Learning Repository [9]. **Tautan harus diakses langsung, bukan melalui salinan pihak ketiga** , agar berkas yang Anda pakai sama dengan yang dirujuk dokumen ini. 

**Tabel 4.1.** Tautan resmi ketiga himpunan data 

|**No.**|**Himpunan data**|**Tautan dan pengenal tetap**|
|---|---|---|
|D1|Gas Sensor Array Under Flow<br>Modulation|https://archive.ics.uci.edu/dataset/308/gas+sensor+array+under+flow+<br>modulation<br>DOI: 10.24432/C5BG7G<br>Lisensi: CC BY 4.0 [10]|
|D2|Gas Sensor Array Drift<br>Dataset at Different<br>Concentrations|https://archive.ics.uci.edu/dataset/270/gas+sensor+array+drift+dataset<br>DOI: 10.24432/C5MK6M<br>Lisensi: CC BY 4.0 [11]|
|D3|Gas Sensor Array Under<br>Dynamic Gas Mixtures|https://archive.ics.uci.edu/dataset/322/gas+sensor+array+under+<br>dynamic+gas+mixtures<br>DOI: 10.24432/C5WP4C<br>Lisensi: CC BY 4.0 [12]|



#### **Catatan tentang nama D2** 

Potongan alamat pada tautan D2 berbunyi gas+sensor+array+drift+dataset, sedangkan nama resmi himpunan datanya pada laman UCI adalah _Gas Sensor Array Drift Dataset at Different Concentrations_ . Pakailah nama resmi pada laporan, dan sertakan tautan serta DOI agar tidak ada keraguan tentang himpunan data yang dimaksud. 

#### **Kewajiban atribusi** 

Ketiga himpunan data berlisensi CC BY 4.0. Setiap laporan, poster, dan slide wajib mencantumkan nama himpunan data, nama donatur, DOI, dan lisensinya. Artikel asal himpunan data juga wajib disitasi: D1 pada [1], D2 pada [2] serta tindak lanjut kalibrasinya [3], dan D3 pada [4]. 

## **4.2 Metadata hasil pemeriksaan laman UCI** 

Tabel 4.2 dirangkum dari pemeriksaan laman UCI masing-masing himpunan data pada 4 Desember 2026. **Mahasiswa wajib memeriksa kembali** laman dan berkas dokumentasi di dalam arsip sebelum menetapkan format masukan, label, dan pembagian data, karena laman repositori dapat diperbarui. 

### **4.2.1 D1 — Gas Sensor Array Under Flow Modulation** 

Pengukuran dilakukan pada kamar berukuran 70 ml dengan ventilator Harvard Apparatus yang memodulasi aliran pada sekitar 5 tarikan per menit, yaitu sekitar 0,08 Hz. Setiap pengukuran terdiri atas paparan 3 menit diikuti pemulihan 2 menit, dengan pengenceran 10 µl. Berkas mentah berisi pencuplikan 25 Hz selama 5 menit, sehingga terdapat 7.500 titik per sensor per pengukuran. 

8 

4.3. KARTU DATA YANG WAJIB DIBUAT 

Laman UCI menyebut rantai pra-pemrosesan berikut, dan rantai itulah yang menghasilkan berkas fitur: normalisasi relatif terhadap garis dasar, ( _R_ ( _t_ ) _− R_ 0) _/R_ 0; lalu _median filter_ ; lalu tapis Butterworth orde tiga dengan pelewat bawah pada 0,01 Hz dan pelewat atas pada 0,07 Hz. Fitur diambil dari 13 siklus pernapasan pertama. 

#### **Dua kesulitan khas D1** 

1. Jumlah seri waktu hanya 58 untuk 12 kelas, dan kelas air hanya memiliki 8 sampel. Dengan ukuran sebesar ini, satu pembagian uji tunggal tidak informatif; gunakan validasi silang dan laporkan sebaran, bukan satu angka. 

2. Lima _batch_ diambil pada empat hari berbeda. Pembagian acak akan menempatkan pengukuran dari satu hari yang sama di sisi latih dan sisi uji sekaligus, dan itu membuat angka kinerja terlalu optimistis. Lihat Bagian 6. 

### **4.2.2 D2 — Gas Sensor Array Drift Dataset at Different Concentrations** 

Himpunan data ini dikumpulkan dari Januari 2008 sampai Februari 2011 dan disusun menjadi sepuluh _batch_ menurut bulan pengambilan, seperti pada Tabel 4.3. Setiap instans memiliki 128 fitur, yaitu delapan fitur untuk masing-masing dari 16 sensor. Berkasnya memakai format libsvm, dengan label kelas dan nilai konsentrasi pada awal baris dalam bentuk kelas;konsentrasi, diikuti pasangan indeks:nilai. 

#### **D2 adalah himpunan data tentang waktu** 

Perhatikan ketidakseragaman jarak antar- _batch_ : B9 memuat bulan ke-24 dan ke-30, dan B10 memuat bulan ke-36. Jarak yang tidak seragam ini bukan cacat data, melainkan inti persoalannya. Model yang dilatih pada B1 dan diuji pada B10 menjawab pertanyaan yang berbeda dari model yang dilatih pada B1–B9. Nyatakan pertanyaan mana yang Anda jawab. 

### **4.2.3 D3 — Gas Sensor Array Under Dynamic Gas Mixtures** 

Dua berkas, ethylene_CO.txt dan ethylene_methane.txt, masing-masing memuat sekitar 12 jam perekaman kontinu pada 100 Hz dengan tegangan pemanas tetap 5 V. Susunan kolomnya adalah: waktu dalam detik; setelan konsentrasi metana atau karbon monoksida dalam ppm; setelan konsentrasi etilena dalam ppm; lalu 16 pembacaan sensor. Laman UCI menyatakan hubungan konversi kΩ = 40000 _/Si_ untuk mengubah pembacaan menjadi resistansi. 

#### **D3 besar, dan ukuran itu mengubah cara kerja** 

Dengan 4,17 juta baris, memuat seluruh berkas ke memori lalu mengacaknya bukan pendekatan yang baik. Bacalah secara bertahap ( _chunked_ ), bangun jendela waktu dengan indeks, dan simpan hasil ekstraksi fitur ke berkas perantara. Catat jumlah baris yang Anda baca dan yang Anda buang; angka itu termasuk yang wajib dilaporkan. 

## **4.3 Kartu data yang wajib dibuat** 

Setiap kelompok 5A wajib membuat satu **kartu data** per himpunan data yang dipakai, sebagai keluaran Milestone M1. Kartu data adalah berkas ringkas berisi butir-butir berikut, dan menjadi dasar seluruh keputusan pembagian data. 

**K1.** Nama resmi himpunan data, tautan, DOI, lisensi, dan tanggal unduh. 

**K2.** Jumlah berkas, nama berkas, ukuran berkas, dan **hash SHA-256** setiap berkas yang diunduh. 

Teknologi IoT 5A & 5C 

9 

BAGIAN 4. HIMPUNAN DATA DAN SUMBERNYA 

**Tabel 4.2.** Metadata ketiga himpunan data, hasil pemeriksaan laman UCI pada 4 Desember 2026 

||**D1 — Flow Modulation**|**D2 — Drift**|**D3 — Dynamic Mixtures**|
|---|---|---|---|
|Donatur|Ziyatdinov, Fonollosa|Vergara|Fonollosa|
|Tanggal donasi|2014-09-09|2013-10-22|2015-03-19|
|Jumlah instans|58 seri waktu|13.910|4.178.504 baris|
|Jumlah sensor|16 Figaro TGS|16|16 Figaro TGS|
|Susunan sensor|5 model_×_2 suhu pemanas=<br>10 profil pengondisian|16 sensor, 8 fitur per sensor|4 tipe _×_ 4 unit: TGS-2600,<br>TGS-2602, TGS-2610, TGS-<br>2620|
|Atribut|432<br>atribut<br>fitur;<br>120.000<br>atribut mentah|128 fitur|19 kolom|
|Target|12 kelas, termasukair|6 gas dengan nilai konsentrasi|2 setelan konsentrasi simultan|
|Laju cuplik|25 Hz selama 5 menit=7.500<br>titik per sensor|Tidak berupa seri waktu pada<br>berkas fitur|100 Hz, berkas_≈_12 jam kon-<br>tinu|
|Struktur<br>pengelompokan|5 _batch_ dalam 4 hari: 19, 10,<br>10, 11, 8|10_batch_menurut bulan|2 berkas kampanye|
|Berkas utama|rawdata.csv.gz,<br>features.csv|Format libsvm|ethylene_CO.txt,<br>ethylene_methane.txt|



**Tabel 4.3.** Pengelompokan _batch_ dan rentang konsentrasi pada D2 

|**Batch**|**Bulan ke-**|||
|---|---|---|---|
|B1<br>B2|1–2<br>3, 4, 8, 9, 10|**Gas**|**Rentang (ppmv)**|
|B3|11–13|Etanol|10–600|
|B4|14–15|Etilena|10–300|
|B5|16|Amonia|50–1000|
|B6|17–20|Asetaldehida|5–500|
|B7|21|Aseton|12–1000|
|B8|22–23|Toluena|10–100|
|B9|24, 30|||
|B10|36|||



Teknologi IoT 5A & 5C 

10 

4.3. KARTU DATA YANG WAJIB DIBUAT 

- **K3.** Jumlah baris atau seri waktu yang terbaca, hasil hitungan sendiri, bukan dikutip dari laman. 

- **K4.** Daftar kolom beserta satuannya, dan kolom mana yang menjadi masukan, mana yang menjadi target, mana yang menjadi pengenal kelompok. 

- **K5.** Distribusi kelas atau sebaran target, termasuk kelas yang paling jarang. 

- **K6.** Jumlah nilai hilang, nilai di luar rentang, dan baris yang dibuang beserta alasannya. 

- **K7.** Variabel pengelompokan yang akan dipakai untuk pembagian data, dan alasan pemilihannya. 

- **K8.** Selisih antara metadata laman dan hasil hitungan sendiri, bila ada. **Selisih tidak boleh disembunyikan** ; laporkan dan jelaskan. 

#### **Keluaran bagian ini** 

data/kartu_data_D1.md, kartu_data_D2.md, kartu_data_D3.md, beserta data/ checksums.sha256 dan skrip yang membangkitkannya. 

Teknologi IoT 5A & 5C 

11 

## **BAGIAN 5** 

# **Kelas 5A — Alur Pelatihan Python** 

## **5.1 Gambaran alur** 

Gambar 5.1 memperlihatkan alur pelatihan dari arsip unduhan sampai berkas bobot yang siap disematkan ke firmware. Tiga titik berbentuk belah ketupat adalah _gerbang mutu_ : alur tidak boleh dilanjutkan sebelum gerbang itu terlewati, dan kegagalan di gerbang wajib dicatat, bukan dilewati dengan menurunkan ambang. 



<!-- Start of picture text -->
Verifikasi hash Pembacaan bertahap Kartu data<br>arsip UCI<br>SHA-256 per berkas chunk, bukan sekali muat hitung ulang metadata<br>tidak: periksa pembacaan<br>G1<br>metadata<br>cocok?<br>Metrik Pelatihan + CV bersarang Ekstraksi fitur Penetapan pembagian<br>macro-F1, MAE, matriks seed tercatat di dalam lipatan saja grup, batch, waktu<br>tidak: perbaiki pembagian<br>G2<br>bebas<br>kebocoran?<br>Penyempitan model Kuantisasi Vektor uji acuan Ekspor ke Rust<br>pangkas fitur, batasi ukuran int8 / fixed-point 100 masukan + keluaran array const + hash<br>tidak: ulangi kuantisasi<br>G3<br>selisih<br>≤ ambang?<br>bobot siap disematkan<br><!-- End of picture text -->

**Gambar 5.1.** Alur pelatihan Python. Belah ketupat adalah gerbang mutu; panah merah putus-putus adalah jalur pengulangan ketika gerbang gagal dilewati. 

## **5.2 Tiga tugas pemodelan** 

Setiap kelompok 5A mengerjakan **satu** dari tiga tugas pemodelan berikut, sesuai pembagian yang ditetapkan dosen. Satu kelompok tidak mengerjakan ketiganya; yang dinilai adalah kedalaman, bukan cakupan. 

## **5.3 Rincian tahapan** 

12 

5.3. RINCIAN TAHAPAN 

**Tabel 5.1.** Tiga tugas pemodelan pada Kelas 5A 

|**Kode**|**Data**|**Jenis**|**Rumusan**|
|---|---|---|---|
|P1|D1 Flow modulation|Klasifikasi 12 kelas|Dari fitur 13 siklus pertama, tentukan kelas sampel. La-<br>porkan matriks kerancuan penuh dan perlakuan atas kelas<br>airyang hanya memiliki 8 sampel.|
|P2|D2 Drift|Klasifikasi 6 gas, tahan<br>pergeseran|Latih pada_batch_awal, uji pada_batch_yang lebih baru. La-<br>porkan kinerja sebagai fungsi jarak_batch_, bukan satu angka<br>tunggal.|
|P3|D3 Dynamic mixtures|Regresi konsentrasi|Dari jendela waktu pembacaan 16 sensor, perkirakan kon-<br>sentrasi etilena dan gas pendamping.<br>Laporkan MAE,<br>RMSE, bias, dan_R_<sup>2 </sup>per gas.|



### **5.3.1 Pembacaan data dan verifikasi** 

- **Apa** Membaca berkas asli menjadi struktur data yang terkelola, dan membuktikan bahwa berkas yang dibaca adalah berkas yang diunduh. 

**Mengapa** Perbedaan satu baris pada pembacaan dapat mengubah seluruh angka hilir, dan tanpa hash tidak ada cara membuktikan bahwa berkas tidak berubah. 

- **Bagaimana** Hitung SHA-256 setiap berkas sebelum diekstrak. Untuk D3, baca bertahap dengan ukuran potongan tetap. Untuk D2, tulis pembaca libsvm sendiri atau pakai pembaca pustaka, lalu bandingkan jumlah baris yang terbaca dengan jumlah baris berkas. 

- **Keluaran** data/checksums.sha256, src/muat.py, catatan jumlah baris terbaca dan terbuang. 

- **Penilaian** Hash ada dan cocok; jumlah baris terbaca dijelaskan; selisih terhadap metadata laman dilaporkan. 

### **5.3.2 Pra-pemrosesan** 

**Apa** Mengubah pembacaan mentah menjadi masukan model. **Mengapa** Rantai pra-pemrosesan menentukan apa yang dapat dipelajari model, dan harus identik antara Python dan perangkat. 

- **Bagaimana** Untuk D1, nyatakan apakah Anda memakai features.csv atau membangun fitur sendiri dari rawdata.csv.gz; bila membangun sendiri, terapkan normalisasi ( _R_ ( _t_ ) _− R_ 0) _/R_ 0 lalu tapis sesuai keterangan laman, dan nyatakan parameter yang Anda pilih. Untuk D3, ubah pembacaan menjadi resistansi dengan kΩ = 40000 _/Si_ lalu bangun jendela waktu. Untuk D2, fitur sudah tersedia; yang perlu diputuskan adalah penskalaan. 

- **Keluaran** src/praproses.py dan satu berkas konfigurasi yang memuat seluruh parameter. **Penilaian** Rantai dapat dijalankan ulang dari konfigurasi; parameter tidak tersebar di dalam kode. 

#### **Penskalaan dipasang pada data latih saja** 

Parameter penskalaan — rata-rata, simpangan baku, nilai minimum dan maksimum — dihitung **hanya** dari lipatan latih, lalu diterapkan ke lipatan uji. Menghitungnya dari seluruh data sebelum pembagian adalah bentuk kebocoran yang paling sering terjadi dan paling sering tidak disadari. Konsekuensinya ada pada Bagian 6. 

### **5.3.3 Pelatihan** 

**Apa** Melatih model yang cukup kecil untuk dijalankan di mikrokontroler. 

Teknologi IoT 5A & 5C 

13 

BAGIAN 5. KELAS 5A — ALUR PELATIHAN PYTHON 

**Mengapa** Model terbaik di komputer tidak otomatis dapat dijalankan di papan. Batas memori dan waktu inferensi adalah bagian dari rumusan masalah, bukan kendala yang ditangani belakangan. 

**Bagaimana** Mulai dari model sederhana sebagai garis dasar: regresi logistik untuk klasifikasi, regresi linier dengan regularisasi untuk regresi. Baru kemudian naikkan kerumitan, dan bandingkan terhadap garis dasar itu. Tetapkan anggaran memori untuk bobot sejak awal, dan tolak model yang melampauinya. 

**Keluaran** src/latih.py, berkas model, hasil/metrik_*.json, hasil/lingkungan. txt berisi versi Python dan seluruh pustaka. 

**Penilaian** Garis dasar ada dan dilaporkan; _seed_ tercatat; anggaran memori dinyatakan dan dipatuhi; hasil dapat diulang. 

#### **Garis dasar bukan formalitas** 

Model rumit yang hanya mengalahkan regresi logistik sebesar satu titik persen, dengan sebaran validasi silang yang saling bertumpang tindih, bukan model yang lebih baik. Pada sesi pertahanan teknis Anda akan diminta menunjukkan sebaran itu, bukan hanya nilai rata-ratanya. 

### **5.3.4 Pelaporan metrik** 

Metrik minimum yang wajib dilaporkan ada pada Tabel 5.2. Nilai tunggal tanpa sebaran tidak diterima: laporkan rata-rata beserta simpangan antar-lipatan, atau laporkan nilai per lipatan. 

**Tabel 5.2.** Metrik wajib menurut jenis tugas 

|**Aspek**|**Klasifikasi (P1, P2)**|**Regresi (P3)**|
|---|---|---|
|Metrik utama|Macro-F1 dan_balanced accuracy_|MAE dan RMSE per gas|
|Metrik pendamping|Akurasi, presisi dan_recall_per kelas|Bias, yaitu rata-rata galat bertanda, dan_R_<sup>2</sup>|
|Sajian wajib|Matriks kerancuan penuh,<br>bukan hanya<br>ringkasannya|Diagram sebar prediksi terhadap acuan, dan<br>sebaran residu|
|Sebaran|Nilai per lipatan validasi silang|Nilai per lipatan validasi silang|
|Pada perangkat|Selisih keluaran terhadap Python, waktu infer-<br>ensi p95|Selisih keluaran terhadap Python, waktu infer-<br>ensi p95|



#### **Akurasi menyesatkan pada data ini** 

Pada D1 terdapat 12 kelas dengan sebaran tidak merata, dan kelas air hanya memiliki 8 sampel. Pengklasifikasi yang selalu menebak kelas mayoritas dapat memperoleh akurasi yang terlihat lumayan sementara Macro-F1-nya rendah. Karena itu Macro-F1 dan _balanced accuracy_ ditetapkan sebagai metrik utama, dan akurasi hanya sebagai pendamping. 

#### **Keluaran bagian ini** 

src/ berisi skrip pembacaan, pra-pemrosesan, pelatihan, dan evaluasi; hasil/metrik_*. json; hasil/lingkungan.txt; hasil/matriks_kerancuan.csv atau berkas residu untuk P3; dan berkas data mentah untuk setiap grafik gnuplot yang muncul di laporan. 

Teknologi IoT 5A & 5C 

14 

## **BAGIAN 6** 

# **Kelas 5A — Pembagian Data dan Pencegahan Kebocoran** 

Bagian ini adalah bagian paling menentukan pada penilaian Kelas 5A. Model dengan angka sederhana tetapi protokol validasi yang benar mendapat nilai lebih tinggi daripada model dengan angka mengesankan tetapi protokol yang bocor. 

## **6.1 Apa yang dimaksud kebocoran data** 

Kebocoran data terjadi ketika informasi yang seharusnya hanya ada di sisi uji ikut memengaruhi model atau pemilihan model. Akibatnya angka kinerja menjadi terlalu optimistis, dan penurunan baru terlihat setelah sistem dipasang. Tabel 6.1 mendaftar bentuk kebocoran yang relevan bagi ketiga himpunan data ini. 

**Tabel 6.1.** Bentuk kebocoran yang relevan dan cara mencegahnya 

|**Bentuk**|**Bagaimana terjadi**|**Pencegahan**|
|---|---|---|
|Kebocoran kelompok|Beberapa cuplikan berasal dari<br>satu pengukuran atau satu hari<br>yang sama, lalu tersebar ke sisi<br>latih dan uji.|GroupKFolddengan pengenal kelompok yang benar, atau<br>_Leave-One-Batch-Out_.|
|Kebocoran waktu|Data masa depan dipakai melatih<br>model yang dinilai pada masa<br>lalu.|Pembagian menurut blok waktu, dengan jeda antara blok<br>latih dan blok uji.|
|Kebocoran penskalaan|Rata-rata dan simpangan baku<br>dihitung dari seluruh data<br>sebelum pembagian.|Hitung parameter penskalaan di dalam lipatan latih saja, lalu<br>terapkan ke lipatan uji.|
|Kebocoran pemilihan fitur|Fitur dipilih dengan melihat<br>seluruh data, lalu model dinilai<br>pada subset data yang sama.|Pemilihan fitur ikut masuk ke dalam lipatan, bukan di-<br>lakukan sebelum pembagian.|
|Kebocoran penyetelan|Hiperparameter disetel dengan<br>melihat skor pada himpunan uji.|Validasi silang bersarang: lingkar dalam untuk penyetelan,<br>lingkar luar untuk penilaian.|
|Kebocoran jendela|Jendela waktu yang bertumpang<br>tindih tersebar ke sisi latih dan uji<br>(khusus D3).|Potong menurut blok waktu dan buang jendela yang menye-<br>berangi batas blok.|



## **6.2 Protokol pembagian per himpunan data** 

Gambar 6.1 memperlihatkan protokol yang wajib dipakai untuk ketiga himpunan data. Protokol lain boleh ditambahkan sebagai pembanding, tetapi protokol di gambar ini yang menjadi angka yang dilaporkan. 

### **6.2.1 D1 — GroupKFold menurut batch harian** 

Pengenal kelompok adalah nomor _batch_ , karena kelima _batch_ diambil pada empat hari berbeda dan kondisi lingkungan hari itu ikut tercetak pada pembacaan. Dengan 58 seri waktu dan lima _batch_ , lakukan lima lipatan dengan satu _batch_ utuh sebagai sisi uji setiap kalinya. 

15 

BAGIAN 6. KELAS 5A — PEMBAGIAN DATA DAN PENCEGAHAN KEBOCORAN 



<!-- Start of picture text -->
D1 — GroupKFold menurut batch harian<br>Lipatan ke-3 dari 5: satu batch utuh menjadi sisi uji,<br>B1 (19) B2 (10) B3 (10) B4 (11) B5 (8) empat batch lain menjadi sisi latih. Ulangi untuk<br>setiap batch, lalu laporkan sebaran kelima lipatan.<br>D2 — Leave-One-Batch-Out, arah maju menurut bulan<br>Latih pada batch lebih awal, uji pada batch lebih baru.<br>B1 B2 B3 B4 B5 B6 B7 B8 B9 B10 Laporkan kinerja terhadap jarak batch. Melatih pada B10<br>lalu menguji pada B1 menjawab pertanyaan yang berbeda<br>dan tidak sah sebagai klaim ketahanan pergeseran.<br>waktu: bulan ke-1  → ke-36<br>D3 — Blok waktu dengan jeda, jendela tidak menyeberang<br>Area bergaris adalah jeda. Lebarnya minimum satu panjang<br>blok latih blok uji blok latih jendela penuh, sehingga tidak ada jendela yang memuat<br>cuplikan dari kedua sisi. Nyatakan lebar jeda yang dipakai<br>dan jumlah jendela yang dibuang karenanya.<br>waktu: 0 s  →≈ 12 jam<br>sisi latih sisi uji jeda, dibuang<br><!-- End of picture text -->

**Gambar 6.1.** Protokol pembagian data yang wajib dipakai. Satuan pembagian adalah _batch_ untuk D1 dan D2, dan blok waktu untuk D3. Pembagian acak per baris tidak sah pada ketiganya. 

#### **Kelas yang hilang dari satu lipatan** 

Karena ukuran _batch_ kecil, mungkin ada kelas yang tidak muncul sama sekali pada satu lipatan uji. Itu bukan galat yang harus ditutup dengan memaksakan stratifikasi lintas _batch_ , karena stratifikasi semacam itu justru membocorkan _batch_ . Yang benar: laporkan kelas mana yang absen pada lipatan mana, dan hitung Macro-F1 hanya atas kelas yang hadir, dengan catatan eksplisit. 

### **6.2.2 D2 — Leave-One-Batch-Out arah maju** 

Pakai urutan waktu. Latih pada _batch_ yang lebih awal dan uji pada _batch_ yang lebih baru. Laporkan kinerja sebagai fungsi jarak _batch_ , misalnya kinerja ketika jarak satu _batch_ , lalu dua, dan seterusnya. Satu angka rata-rata tunggal menyembunyikan justru fenomena yang hendak dipelajari. 

#### **Jarak batch bukan jarak waktu** 

Jarak satu _batch_ antara B9 dan B10 setara enam bulan, sedangkan antara B4 dan B5 setara satu bulan. Bila Anda melaporkan kinerja terhadap jarak _batch_ , sertakan juga jarak bulannya, agar pembaca tidak salah menyimpulkan laju penurunan. 

### **6.2.3 D3 — Blok waktu dengan jeda** 

Bagi rekaman menjadi blok waktu berurutan. Antara blok latih dan blok uji, buang satu jeda yang lebarnya sekurang-kurangnya sama dengan panjang jendela yang Anda pakai, sehingga tidak ada satu jendela pun yang memuat cuplikan dari kedua sisi. Catat lebar jeda, panjang jendela, dan jumlah jendela yang dibuang. 

#### **Dua berkas D3 adalah dua kampanye berbeda** 

ethylene_CO.txt dan ethylene_methane.txt adalah dua kampanye pengukuran yang berbeda. Jangan menggabungkannya menjadi satu kolam data lalu membaginya; nyatakan apakah Anda melatih dan menguji di dalam satu kampanye, atau melatih pada satu kampanye dan menguji pada kampanye lain. Dua pilihan itu menjawab pertanyaan yang berbeda, dan keduanya sah selama dinyatakan. 

Teknologi IoT 5A & 5C 

16 

6.3. VALIDASI SILANG BERSARANG 

## **6.3 Validasi silang bersarang** 

Penyetelan hiperparameter dilakukan di lingkar dalam, dan penilaian kinerja di lingkar luar. Skor lingkar luar adalah satu-satunya skor yang boleh dilaporkan sebagai kinerja model. 



<!-- Start of picture text -->
LINGKAR LUAR — penilaian kinerja<br>latih latih latih latihuji latih Skor dari lipatan uji luar adalah<br>angka yang dilaporkan.<br>bagian latih luar dibagi lagi<br>LINGKAR DALAM — penyetelan hiperparameter<br>Hiperparameter terbaik dipilih di sini,<br>latih latih validasilatih latih tanpa pernah melihat lipatan uji luar.<br>Pembagian di kedua lingkar tetap menghormati pengenal kelompok atau blok waktu seperti pada Gambar 6.1.<br><!-- End of picture text -->

**Gambar 6.2.** Validasi silang bersarang. Hiperparameter dipilih di lingkar dalam; kinerja dilaporkan dari lingkar luar. Kedua lingkar tetap memakai satuan pembagian yang menghormati kelompok atau waktu. 

## **6.4 Manifes himpunan uji yang dibekukan** 

#### **Himpunan uji dibekukan, dan pembekuan itu dibuktikan** 

Sebelum penyetelan dimulai, tetapkan satu himpunan uji akhir dan bekukan. Pembekuan dibuktikan dengan **manifes** berisi daftar pengenal baris atau rentang waktu yang masuk himpunan uji, beserta hash SHA-256 manifes itu. Manifes dicatat sebagai _commit_ tersendiri bertanggal, sebelum _commit_ penyetelan pertama. Bila urutan _commit_ menunjukkan manifes berubah setelah penyetelan dimulai, angka kinerja dianggap tidak sah. 

Bentuk manifes minimum: 

**Listing 6.1.** Contoh manifes himpunan uji (ilustratif) 



<!-- Start of picture text -->
1 {<br>2 "schema_version": "1.0",<br>3 "dataset": "D2",<br>4 "dataset_doi": "10.24432/C5MK6M",<br>5 "protokol": "leave-one-batch-out-maju",<br>6 "batch_latih": [1, 2, 3, 4, 5, 6, 7],<br>7 "batch_uji": [8, 9, 10],<br>8 "jumlah_baris_latih": 0,<br>9 "jumlah_baris_uji": 0,<br>10 "seed": 20262027,<br>11 "dibekukan_pada": "YYYY-MM-DDThh:mm:ssZ",<br>12 "catatan": "Angka jumlah baris diisi dari hasil hitungan, bukan dari laman."<br>13 }<br><!-- End of picture text -->

#### **Keluaran bagian ini** 

hasil/manifes_uji.json beserta hash-nya; hasil/skor_per_lipatan.csv sebagai sumber data grafik gnuplot; dan satu bagian laporan berisi pembenaran pemilihan satuan pembagian untuk himpunan data yang Anda pakai. 

Teknologi IoT 5A & 5C 

17 

## **BAGIAN 7** 

# **Kelas 5A — Firmware Rust dan Inferensi di Papan** 

## **7.1 Dua jalur Rust yang sah** 

Terdapat dua jalur pengembangan Rust untuk ESP32-S3, dan keduanya diterima dalam penugasan ini. Pilihan jalur wajib dinyatakan di laporan beserta alasannya, karena pilihan itu menentukan pustaka apa yang tersedia dan bagaimana jaringan dikelola. 

**Tabel 7.1.** Perbandingan dua jalur Rust untuk ESP32-S3 

|**Aspek**|**Jalur A: no_std dengan esp-hal**|**Jalur B: std di atas ESP-IDF**|
|---|---|---|
|Sifat|Bare-metal, tanpa pustaka standar|Ruststdberjalan di atas ESP-IDF|
|Rujukan utama|[5]|[6]|
|Kendali atas perangkat|Lebih langsung|Melalui lapisan ESP-IDF|
|Jaringan dan MQTT|Perlu tumpukan jaringan yang dipilih sendiri|Memanfaatkan fasilitas ESP-IDF|
|OTA|Mekanisme partisi dan penulisan diurus sendiri,<br>mengacu [8]|Dapat memakai antarmuka OTA ESP-IDF [7]|
|Cocok untuk|Kelompok yang ingin memahami lapisan bawah|Kelompok yang memprioritaskan integrasi OTA<br>dan jaringan|



#### **Angka dan nama API tidak disalin ke dokumen ini** 

Nama fungsi, nama tipe, nama fitur _crate_ , serta tata letak partisi berubah antarversi. Dokumen ini dengan sengaja tidak menuliskannya, dan mahasiswa wajib mengambilnya dari dokumentasi resmi versi yang benar-benar dipakai, lalu mencatat nomor versi _crate_ dan ESP-IDF pada laporan. Potongan kode pada bagian ini adalah **kerangka ilustratif** yang memperlihatkan struktur, bukan kode yang siap dikompilasi. 

## **7.2 Struktur firmware** 



<!-- Start of picture text -->
Penjadwal tugas / lingkar utama<br>telemetri<br>akuisisi inferensi klien OTA jaringan diagnostik<br>baca ADC, buffer bobot const, fixed-point susun mu- mesin keadaan Wi-Fi, MQTT, TLS log, penghitung galat<br>atan, publikasi<br>Lapisan abstraksi perangkat: GPIO, I2C, SPI, flash, pewaktu<br>ESP32-S3  ·  ADS1115  ·  larik sensor gas  ·  partisi flash A/B<br><!-- End of picture text -->

Pemisahan modul ini wajib terlihat pada struktur berkas sumber, bukan hanya pada diagram laporan. Modul inferensi 

tidak boleh memanggil modul jaringan, sehingga kesetaraan keluarannya terhadap Python dapat diuji tanpa menyalakan Wi-Fi. 

**Gambar 7.1.** Struktur modul firmware. Inferensi dipisahkan dari akuisisi dan dari jaringan, sehingga selisih keluaran terhadap Python dapat diuji tanpa menyalakan jaringan. 

18 

7.3. DARI MODEL PYTHON KE INFERENSI DI PAPAN 

## **7.3 Dari model Python ke inferensi di papan** 

**Apa** Mengubah bobot model terlatih menjadi larik konstanta di dalam firmware, lalu menjalankan perhitungan inferensi dengan aritmetika yang muat di papan. **Mengapa** Papan tidak memiliki interpreter Python maupun pustaka aljabar linier berpresisi ganda. Yang dapat dibawa hanyalah bobot dan rumus perhitungannya. 

**Bagaimana** Ekspor bobot sebagai larik const dengan tipe yang Anda tetapkan, sertakan parameter penskalaan dan parameter kuantisasi di berkas yang sama, lalu tulis fungsi inferensi yang beroperasi pada tipe tersebut. Bangkitkan berkas Rust itu dari skrip Python, jangan menyalin angka dengan tangan. 

**Keluaran** firmware/src/model.rs hasil bangkitan, skrip pembangkitnya, dan hash SHA-256 berkas bobot yang dipakai. 

**Penilaian** Berkas bobot dapat dibangkitkan ulang dan menghasilkan hash yang sama; tidak ada angka yang disalin manual. 

**Listing 7.1.** Kerangka ilustratif berkas bobot hasil bangkitan. Angka bersifat ilustratif dan bukan hasil pelatihan. 

1 _<mark>// DIBANGKITKAN OLEH tools/ekspor_bobot.py -- JANGAN DIEDIT MANUAL.</mark>_ 2 _<mark>// sumber_model : hasil/model_P2.pkl</mark>_ 3 _<mark>// sha256_model : <isi hash berkas model></mark>_ 4 _<mark>// seed : 20262027</mark>_ 5 _<mark>// skema : int8 simetris, satu skala per lapis</mark>_ 6 7 **<mark>pub const</mark>** <mark>JUMLAH_FITUR : usize = 128;</mark> _<mark>// ilustratif</mark>_ 8 **<mark>pub const</mark>** <mark>JUMLAH_KELAS : usize = 6;</mark> _<mark>// ilustratif</mark>_ 9 10 _<mark>// Parameter penskalaan dihitung HANYA dari lipatan latih.</mark>_ 11 **<mark>pub const</mark>** <mark>FITUR_RERATA : [f32; JUMLAH_FITUR] = [</mark> _<mark>/* ... */</mark>_ <mark>];</mark> 12 **<mark>pub const</mark>** <mark>FITUR_SKALA : [f32; JUMLAH_FITUR] = [</mark> _<mark>/* ... */</mark>_ <mark>];</mark> 13 14 _<mark>// Bobot terkuantisasi beserta skala dekuantisasinya.</mark>_ 15 **<mark>pub const</mark>** <mark>BOBOT_Q : [[i8; JUMLAH_FITUR]; JUMLAH_KELAS] = [</mark> _<mark>/* ... */</mark>_ <mark>];</mark> 16 **<mark>pub const</mark>** <mark>BOBOT_SKALA : f32 = 0.0;</mark> _<mark>// ilustratif</mark>_ 17 **<mark>pub const</mark>** <mark>BIAS : [f32; JUMLAH_KELAS] = [</mark> _<mark>/* ... */</mark>_ <mark>];</mark> 

### **7.3.1 Kuantisasi dan anggaran memori** 

#### **Anggaran memori dinyatakan sebelum pelatihan selesai** 

Tetapkan dan nyatakan di laporan: ukuran maksimum bobot dalam byte, ukuran maksimum penyangga kerja inferensi dalam byte, dan batas atas waktu inferensi dalam milidetik. Ketiga angka itu adalah _batas rancangan_ yang Anda pilih sendiri berdasarkan lembar data papan yang Anda pegang, dan model yang melampauinya ditolak pada gerbang G3 di Gambar 5.1. Dokumen ini tidak menetapkan angkanya karena kapasitas berbeda antarvarian modul. 

Laporkan dampak kuantisasi sebagai tabel perbandingan: metrik model presisi penuh di Python, metrik model terkuantisasi yang masih disimulasikan di Python, dan metrik model terkuantisasi yang benar-benar dijalankan di papan. Ketiga kolom itu sering berbeda, dan perbedaannya informatif. 

Teknologi IoT 5A & 5C 

19 

BAGIAN 7. KELAS 5A — FIRMWARE RUST DAN INFERENSI DI PAPAN 

**Tabel 7.2.** Format pelaporan dampak kuantisasi. Seluruh sel angka diisi dari berkas keluaran pengujian; tabel ini disajikan kosong dengan sengaja. 

|**Besaran**|**Python f32**|**Simulasi int8**|**Papan int8**|**Sumber**|
|---|---|---|---|---|
|Metrik utama||||berkas metrik|
|Ukuran bobot (byte)||||keluaran ekspor|
|Penyangga kerja (byte)|—|||peta memori|
|Waktu inferensi p95 (ms)|—|||log pengukuran|
|Selisih keluaran maks.|—|||berkas vektor uji|



## **7.4 Vektor uji acuan** 

#### **Kesetaraan Python dan papan dibuktikan dengan angka** 

Sebelum jaringan dinyalakan, buktikan bahwa inferensi di papan menghasilkan keluaran yang sama dengan Python. Caranya: 

1. Pilih sekurang-kurangnya **100 vektor masukan** dari sisi uji, termasuk kasus batas: nilai terbesar, nilai terkecil, dan sampel dari kelas paling jarang. 

2. Simpan masukan beserta keluaran Python ke satu berkas acuan. 

3. Tanamkan masukan yang sama ke papan, jalankan inferensi, kirim keluarannya melalui antarmuka serial. 

4. Hitung selisih maksimum dan selisih rata-rata, serta jumlah kasus ketidaksepakatan label. 

Ambang yang Anda tetapkan untuk selisih ini wajib dinyatakan sebelum pengujian, bukan sesudah melihat hasilnya. 

**Listing 7.2.** Kerangka ilustratif pengujian vektor acuan di papan 



<!-- Start of picture text -->
1 // Mode uji: dijalankan tanpa jaringan, keluaran lewat serial.<br>2 // Berkas vektor_acuan.rs dibangkitkan dari hasil/vektor_acuan.csv.<br>3 fn jalankan_uji_acuan() {<br>4 let mut selisih_maks: f32 = 0.0;<br>5 let mut beda_label: u32 = 0;<br>6 for (i, masukan) in VEKTOR_UJI.iter().enumerate() {<br>7 let keluaran = model::inferensi(masukan);<br>8 let acuan = KELUARAN_ACUAN[i];<br>9 // Bandingkan skor dan label; akumulasi statistik selisih.<br>10 // Cetak baris CSV agar hasilnya dapat diolah gnuplot.<br>11 }<br>12 // Cetak ringkasan: selisih maksimum, rata-rata, jumlah beda label.<br>13 let _ = (selisih_maks, beda_label);<br>14 }<br><!-- End of picture text -->

## **7.5 Pengukuran waktu inferensi** 

Laporkan waktu inferensi sebagai sebaran, bukan satu angka. Minimum yang dilaporkan: median, persentil ke-95, dan nilai maksimum, dari sekurang-kurangnya 1000 pengulangan. Nyatakan frekuensi jam yang berlaku saat pengukuran dan apakah _cache_ instruksi dalam keadaan dingin atau panas, karena kedua hal itu mengubah angka secara berarti. 

#### **Keluaran bagian ini** 

firmware/ berisi sumber Rust lengkap dengan berkas dependensi; firmware/src/model. rs hasil bangkitan beserta skrip pembangkitnya; hasil/vektor_acuan.csv dan hasil/ 

Teknologi IoT 5A & 5C 

20 

7.5. PENGUKURAN WAKTU INFERENSI 

uji_acuan_papan.csv; hasil/waktu_inferensi.csv sebagai sumber data grafik gnuplot; dan hash SHA-256 berkas biner firmware yang diuji. 

Teknologi IoT 5A & 5C 

21 

## **BAGIAN 8** 

# **Kelas 5A — Pemutaran Ulang Data dan Akuisisi Langsung** 

## **8.1 Mengapa dua mode diperlukan** 

Himpunan data UCI diambil dengan peralatan laboratorium yang tidak tersedia di ruang kuliah: kamar gas terkendali, ventilator pemodulasi aliran, dan sistem pengenceran terkalibrasi. Karena itu penugasan ini memisahkan dua mode kerja yang keduanya wajib dijalankan. 

**Tabel 8.1.** Dua mode operasi perangkat 

|**Aspek**|**Mode replay**|**Mode live**|
|---|---|---|
|Sumber data|Cuplikan himpunan data UCI yang ditanam di<br>perangkat atau dialirkan lewat serial|Pembacaan sensor gas yang benar-benar ter-<br>pasang|
|Label acuan|Tersedia, berasal dari himpunan data|Tidak tersedia, kecuali Anda menciptakan pa-<br>paran terkendali sendiri|
|Yang dibuktikan|Kesetaraan inferensi papan terhadap Python, dan<br>kebenaran rantai telemetri|Bahwa rantai akuisisi, pengkondisian sinyal, dan<br>ADC bekerja|
|Penanda muatan|"mode":<br>"replay" dan "synthetic":<br>false|"mode":<br>"live"|
|Boleh dipakai untuk<br>klaim akurasi|Ya, terhadap label himpunan data|**Tidak**, kecuali ada acuan independen yang Anda<br>jelaskan|



#### **Batas klaim yang paling sering dilanggar** 

Angka akurasi dari mode replay **tidak boleh** disajikan sebagai akurasi sistem dalam mengenali gas nyata di ruangan. Yang dibuktikan mode replay adalah bahwa model yang dilatih di Python berjalan benar di papan, bukan bahwa larik sensor Anda dapat mengenali gas. Pembacaan mode live tanpa acuan hanya boleh dilaporkan sebagai pembacaan, bukan sebagai hasil pengenalan yang benar atau salah. 

## **8.2 Mode replay** 

**Apa** Memasukkan cuplikan himpunan data ke jalur inferensi di papan seolah berasal dari sensor, lalu memeriksa keluarannya terhadap label yang diketahui. **Mengapa** Ini satu-satunya cara memverifikasi keseluruhan rantai, dari pra-pemrosesan di papan sampai muatan yang diterima platform, dengan jawaban yang sudah diketahui. **Bagaimana** Pilih cuplikan yang muat di flash, atau alirkan dari komputer lewat serial dengan protokol sederhana. Jaga agar pra-pemrosesan di papan identik dengan pra-pemrosesan Python; perbedaan satu langkah tapis akan muncul sebagai selisih keluaran dan harus ditelusuri sampai tuntas. 

**Keluaran** hasil/replay_hasil.csv berisi satu baris per cuplikan dengan label acuan, label prediksi, skor, dan waktu inferensi. **Penilaian** Selisih terhadap keluaran Python di bawah ambang yang telah dinyatakan; jumlah ketidaksepakatan label dilaporkan, bukan disembunyikan. 

22 

8.3. MODE LIVE 

#### **Pra-pemrosesan adalah sumber selisih terbesar** 

Bila selisih keluaran papan terhadap Python lebih besar dari yang diperkirakan dari kuantisasi semata, periksa pra-pemrosesan sebelum menyalahkan aritmetika. Urutan operasi, titik pemotongan tapis, penanganan nilai di luar rentang, dan arah pembulatan adalah tempat perbedaan biasanya bersembunyi. Catat hasil penelusuran ini di laporan; penelusuran galat yang terdokumentasi dinilai. 

## **8.3 Mode live** 

**Apa** Membaca larik sensor gas yang benar-benar terpasang melalui pengubah analog ke digital, lalu menjalankan inferensi atas pembacaan itu. 

**Mengapa** Menunjukkan bahwa rantai perangkat keras bekerja, dan memunculkan persoalan nyata yang tidak ada pada data arsip: derau, hanyutan garis dasar, waktu pemanasan, dan pengaruh suhu serta kelembapan ruangan. 

**Bagaimana** Dokumentasikan rangkaian pengkondisian sinyal, alamat dan laju pembacaan pengubah analog ke digital, serta waktu pemanasan sensor sebelum pembacaan dianggap sah. Rekam garis dasar selama periode tanpa paparan, dan laporkan hanyutannya. 

**Keluaran** hasil/live_rekaman.csv, satu berkas per sesi, dengan penanda waktu; skema rangkaian; catatan kondisi ruangan. 

**Penilaian** Garis dasar terekam dan dilaporkan; waktu pemanasan dinyatakan; keterbatasan klaim dinyatakan eksplisit. 

#### **Perbedaan larik sensor Anda dengan larik UCI** 

Himpunan data D1 memakai 16 sensor Figaro dengan sepuluh profil pengondisian, dan D3 memakai empat tipe sensor Figaro dengan empat unit masing-masing. Larik yang Anda pasang hampir pasti berbeda dalam jumlah, tipe, maupun cara pengondisiannya. Akibatnya, model yang dilatih pada data UCI **tidak** dapat diharapkan bekerja pada larik Anda tanpa kalibrasi ulang. Itu bukan kegagalan penugasan; itu temuan yang wajib Anda laporkan beserta penjelasan mengapa demikian. 

## **8.4 Diagram alur kedua mode** 



<!-- Start of picture text -->
Bandingkan ke acuan<br>label diketahui<br>replay Cuplikan UCI Pra-pemrosesan<br>flash atau serial identik dengan Python<br>Inferensi Susun muatan<br>mode? publikasi MQTT<br>bobot const tambah medan mode<br>Larik sensor Pra-pemrosesan<br>live ADS1115, I2C identik dengan Python<br>Rekam garis dasar<br>tanpa paparan<br>Jalur hijau tidak memiliki label acuan. Angka dari jalur hijau<br>dilaporkan sebagai pembacaan, bukan sebagai akurasi.<br><!-- End of picture text -->

**Gambar 8.1.** Alur kedua mode operasi. Keduanya memakai rantai pra-pemrosesan dan inferensi yang sama; yang berbeda adalah sumber data dan ketersediaan label acuan. 

Teknologi IoT 5A & 5C 

23 

BAGIAN 8. KELAS 5A — PEMUTARAN ULANG DATA DAN AKUISISI LANGSUNG 

#### **Keluaran bagian ini** 

hasil/replay_hasil.csv; hasil/live_rekaman.csv beserta catatan sesi; dok/ skema_pengkondisian.pdf atau gambar setara; dok/catatan_kalibrasi.md berisi waktu pemanasan, garis dasar, dan hanyutan yang terukur. 

Teknologi IoT 5A & 5C 

24 

## **BAGIAN 9** 

# **Bersama — Kontrak Komunikasi MQTT** 

#### **Wajib dibaca kedua kelas** 

Bagian ini adalah titik kopling tunggal antara Kelas 5A dan Kelas 5C. Kesepakatan di sini dibekukan pada Milestone M2. Rincian lengkap topik dan medan muatan ada pada Lampiran A; bagian ini menjelaskan prinsipnya dan alasan di balik setiap aturan. 

## **9.1 Ruang nama topik** 

Gambar 9.1 memperlihatkan susunan ruang nama topik. Susunannya dipilih agar hak akses dapat diberikan per perangkat dengan satu pola berkartu-liar, dan agar langganan platform tidak perlu menyebut setiap perangkat satu per satu. 



<!-- Start of picture text -->
iot5/{tenant}/{device_id}<br>/inference 5A terbit  → 5C baca<br>telemetry<br>/raw 5A terbit, laju dibatasi<br>/health 5A terbit, berkala<br>event /alarm 5A terbit saat ambang terlampaui<br>/status 5A terbit: keadaan mesin OTA<br>ota /offer 5C terbit: manifes versi baru<br>/chunk 5C terbit: potongan biner<br>/ack 5A terbit: konfirmasi potongan<br>state<br>/online pesan  retained +  will<br>diterbitkan perangkat (5A) diterbitkan platform (5C)<br>{tenant} memisahkan kelompok; {device_id} unik per papan dan tidak pernah dipakai ulang.<br><!-- End of picture text -->

**Gambar 9.1.** Ruang nama topik MQTT. Satu pola berkartu-liar seperti iot5/+/+/telemetry/# cukup bagi platform untuk berlangganan seluruh telemetri, sementara hak akses tetap dapat dibatasi per perangkat. 

## **9.2 Aturan rancangan yang mengikat** 

- **M1. Satu perangkat satu device_id.** Pengenal bersifat tetap, unik, dan tidak dipakai ulang setelah papan diganti. Pengenal ini muncul di topik _dan_ di dalam muatan, sehingga pesan tetap dapat ditelusuri setelah dicatat terpisah dari topiknya. 

- **M2. Versi skema dibawa di muatan.** Medan schema_version wajib ada. Penerima menolak versi yang tidak dikenal dan mencatat penolakan itu. 

- **M3. Satuan dinyatakan, bukan diasumsikan.** Setiap besaran numerik memiliki satuan yang tertulis di kontrak. Angka tanpa satuan yang disepakati adalah sumber kesalahan integrasi yang paling mahal. 

- **M4. Penanda waktu memakai UTC dengan zona eksplisit.** Perangkat yang belum tersinkronisasi waktu wajib menandai hal itu, bukan mengirim penanda waktu palsu. 

25 

BAGIAN 9. BERSAMA — KONTRAK KOMUNIKASI MQTT 

- **M5. Muatan diberi pengenal pesan.** Medan msg_id yang unik per perangkat memungkinkan platform membuang duplikat. 

- **M6. Laju publikasi dibatasi di perangkat.** Topik /raw khususnya dapat membanjiri broker; batas laju ditetapkan di kontrak dan ditegakkan di sisi perangkat, bukan hanya diharapkan. 

- **M7. Tidak ada kredensial di dalam muatan.** Tidak ada kata sandi, token, maupun kunci yang pernah dikirim melalui topik telemetri. 

## **9.3 Tingkat mutu layanan dan penanganan duplikat** 

MQTT menyediakan tiga tingkat mutu layanan [13]. Pilihannya berkonsekuensi, dan konsekuensi itu wajib ditangani di kode, bukan diabaikan. 

**Tabel 9.1.** Pilihan QoS per jenis topik dan konsekuensinya 

|**Topik**|**QoS**|**Alasan**|**Konsekuensi yang wajib ditangani**|
|---|---|---|---|
|telemetry/raw|0|Volume tinggi, kehilangan<br>satu cuplikan dapat<br>ditoleransi|Platform tidak boleh mengandalkan kelengkapan deret<br>ini untuk statistik resmi.|
|telemetry/|1|Hasil inferensi bernilai dan|**Duplikat mungkin terjadi.** Platform wajib membuang|
|inference||tidak boleh hilang|duplikat berdasarkanmsg_id.|
|event/alarm|1|Kejadian penting|Duplikat wajib dibuang; alarm ganda tidak boleh men-<br>jadi dua catatan.|
|ota/offer,|1|Potongan firmware tidak|Potongan ganda wajib ditangani idempoten berdasarkan|
|ota/chunk||boleh hilang|nomor urut.|
|state/online|1,_retained_|Pelanggan baru perlu tahu<br>keadaan terakhir|Pesan_retained_wajib dibersihkan saat perangkat dihen-<br>tikan permanen.|



#### **QoS 1 berarti sekurang-kurangnya sekali, bukan tepat sekali** 

Pengujian wajib **membuktikan** bahwa deduplikasi bekerja, bukan hanya mengklaimnya. Caranya: paksa pengiriman ulang dengan memutus jaringan di tengah sesi, lalu tunjukkan bahwa jumlah baris tersimpan di basis data sama dengan jumlah pesan unik yang diterbitkan, bukan jumlah pesan yang tiba. Bukti ini masuk matriks pengujian Lampiran C pada baris T-MQTT-04. 

## **9.4 Keadaan daring dan pesan wasiat** 

Perangkat menerbitkan pesan _retained_ pada state/online saat tersambung, dan mendaftarkan _will message_ agar broker menerbitkan keadaan luring bila sambungan terputus tanpa pemberitahuan. Dengan begitu dasbor 5C dapat membedakan tiga keadaan: perangkat daring, perangkat luring dengan pemberitahuan, dan perangkat luring karena hilang kontak. 

#### **Mengapa tiga keadaan, bukan dua** 

Perangkat yang mati karena kehabisan daya terlihat sama dengan perangkat yang berhenti karena gagal _boot_ setelah OTA, bila platform hanya mengenal daring dan luring. Membedakan keduanya adalah syarat agar kegagalan OTA dapat dideteksi dari platform, dan itulah yang diuji pada Bagian 10. 

Teknologi IoT 5A & 5C 

26 

9.5. KEAMANAN TRANSPORT DAN PEMBATASAN HAK AKSES 

## **9.5 Keamanan transport dan pembatasan hak akses** 

- Sambungan memakai TLS bila broker yang disediakan mendukungnya. Konfigurasi broker mengacu dokumentasi resmi [14]. 

- Setiap perangkat memiliki kredensial sendiri, dengan hak terbit dan langganan dibatasi pada ruang nama iot5/{tenant}/{device_id}/# miliknya. 

- Kredensial **tidak pernah** ditulis di dalam sumber program yang diserahkan, maupun di riwayat _commit_ . Lihat Bagian 17 untuk cara menanganinya. 

- Bila platform yang dipakai adalah ThingsBoard, perhatikan bahwa susunan topiknya sendiri sudah baku [15]; dalam hal itu kontrak di dokumen ini diterapkan sebagai struktur _muatan_ , dan pemetaan topiknya dicatat di lampiran laporan. 

#### **Keluaran bagian ini** 

Dokumen kontrak v1.0 sebagai berkas tersendiri di dalam _repo_ kedua kelas, dengan isi sesuai Lampiran A; skrip penerbit tiruan milik 5A; skrip pelanggan pencatat milik 5C; dan catatan uji T-MQTT-01 sampai T-MQTT-06 pada matriks pengujian. 

Teknologi IoT 5A & 5C 

27 

## **BAGIAN 10** 

# **Bersama — Pembaruan Firmware OTA** 

#### **Wajib dibaca kedua kelas** 

Pembaruan OTA adalah satu-satunya bagian penugasan yang dapat membuat perangkat tidak dapat dipulihkan dari jarak jauh. Karena itu rancangannya dinilai dari perilakunya ketika _gagal_ , bukan ketika berhasil. Kelompok yang hanya dapat menunjukkan OTA berhasil, tanpa dapat menunjukkan _rollback_ bekerja, dianggap belum menyelesaikan Milestone M6. 

## **10.1 Prinsip rancangan** 

- **O1. Dua slot, bukan satu.** Firmware baru ditulis ke slot yang sedang tidak berjalan. Slot yang sedang berjalan tidak pernah ditimpa, sehingga selalu ada firmware yang diketahui dapat berjalan. Tata letak partisi mengacu dokumentasi resmi [8]. 

- **O2. Verifikasi sebelum** **_boot_ , bukan sesudah.** Hash SHA-256 seluruh biner diperiksa terhadap manifes sebelum slot ditandai dapat di- _boot_ . 

- **O3. Firmware baru harus membuktikan dirinya.** Setelah _boot_ pertama, firmware baru menjalankan uji mandiri dan mengirim konfirmasi. Tanpa konfirmasi dalam tenggat yang ditetapkan, perangkat kembali ke slot lama. 

- **O4. Penurunan versi dicegah secara baku.** Nomor versi monoton diperiksa; penurunan versi hanya dilakukan melalui jalur _rollback_ atau dengan penanda eksplisit di manifes. 

- **O5. Setiap transisi keadaan dilaporkan.** Platform harus dapat merekonstruksi riwayat lengkap dari ota/status, termasuk kegagalan. 

## **10.2 Mesin keadaan klien OTA** 

Gambar 10.1 adalah mesin keadaan yang wajib diimplementasikan. Nama keadaan pada gambar adalah nama yang wajib dipakai pada medan state di topik ota/status, sehingga platform 5C dapat menafsirkannya tanpa penerjemahan. 

## **10.3 Pembagian pekerjaan OTA** 

#### **Tanggung jawab Kelas 5A — klien** 

- Mengimplementasikan kesepuluh keadaan pada Gambar 10.1 dan menerbitkan setiap transisi ke ota/status. 

- Memeriksa manifes: nomor versi, ukuran total, jumlah potongan, dan SHA-256. 

- Menulis potongan ke slot pasif secara idempoten, sehingga potongan ganda tidak merusak hasil. 

- Menjalankan uji mandiri setelah _boot_ : sekurang-kurangnya pembacaan sensor berhasil, inferensi atas satu vektor acuan menghasilkan keluaran yang benar, dan sambungan MQTT terbentuk. 

- Mengatur pengawas waktu agar perangkat kembali ke slot lama bila konfirmasi tidak terkirim dalam tenggat. 

28 

10.3. PEMBAGIAN PEKERJAAN OTA 



<!-- Start of picture text -->
slot pasif dibuang, versi lama tetap berjalan<br>IDLE<br>manifes diterima di ota/offer;<br>versi lebih tinggi, ruang cukup<br>OFFERED<br>manifes tidak sah<br>atau versi lebih rendah slot pasif dihapus,<br>unduhan dimulai<br>FAILED tenggat unduhan habis DOWNLOADING<br>seluruh potongan diterima,<br>jumlah sesuai manifes<br>hash tidak cocok<br>VERIFYING<br>SHA-256 cocok dengan manifes slot baru menjadislot aktif<br>READY_TO_BOOT<br>slot pasif ditandai dapat di- boot<br>REBOOTING<br>gagal  boot ,<br>pengawas waktu memicu boot pertama dari slot baru<br>ROLLED_BACK atau lewat tenggatuji mandiri gagal SELF_TEST<br>uji mandiri lulus,<br>konfirmasi dikirim<br>CONFIRMED<br>slot lama dipulihkan dan dikonfirmasi ulang<br>jalur berhasil gagal sebelum  boot : slot aktif tidak disentuh<br>gagal sesudah  boot : pengawas waktu memulihkan slot lama<br><!-- End of picture text -->

**Gambar 10.1.** Mesin keadaan klien OTA. Sepuluh nama keadaan pada gambar ini adalah nama yang wajib dipakai pada medan state di topik ota/status. Kegagalan sebelum _boot_ tidak berisiko karena slot aktif tidak disentuh; kegagalan sesudah _boot_ ditangani pengawas waktu. 

Teknologi IoT 5A & 5C 

29 

BAGIAN 10. BERSAMA — PEMBARUAN FIRMWARE OTA 

#### **Tanggung jawab Kelas 5C — server** 

- Menyimpan biner firmware beserta metadatanya di registri: versi, hash, ukuran, tanggal unggah, dan catatan perubahan. 

- Membangkitkan manifes sesuai Lampiran B dan menerbitkannya ke ota/offer perangkat sasaran. 

- Memotong biner menjadi potongan berukuran tetap dan menerbitkannya, dengan pengendalian laju agar broker tidak kewalahan. 

- Memantau ota/status dan ota/ack, menampilkan kemajuan per perangkat di dasbor, dan mendeteksi perangkat yang mandek. 

- Mencatat riwayat lengkap setiap kampanye OTA, termasuk yang gagal. 

## **10.4 Pengujian yang wajib dibuktikan** 

**Tabel 10.1.** Skenario OTA yang wajib diuji dan bukti yang diminta 

|**Kode**|**Skenario**|**Bukti yang diserahkan**|
|---|---|---|
|T-OTA-01|Pembaruan normal berhasil|Rekaman ota/status memuat urutan IDLE sampai CON-<br>FIRMED, dan versi yang dilaporkan sesudahnya adalah versi baru.|
|T-OTA-02|Manifes dengan hash salah|Perangkat berhenti di FAILED, slot aktif tidak berubah, perangkat<br>tetap melayani telemetri.|
|T-OTA-03|Unduhan terputus di tengah|Perangkat mencapai FAILED karena tenggat, lalu kembali ke IDLE<br>tanpa kehilangan fungsi.|
|T-OTA-04|Firmware baru gagal uji mandiri|Urutan status mencapai SELF_TEST lalu ROLLED_BACK; versi<br>yang berjalan sesudahnya adalah versi lama.|
|T-OTA-05|Firmware baru gagal_boot_|Pengawas waktu memicu pemulihan; status ROLLED_BACK terkirim<br>setelah perangkat hidup kembali dengan versi lama.|
|T-OTA-06|Penurunan versi ditolak|Manifes dengan versi lebih rendah ditolak di OFFERED, dengan<br>alasan penolakan tercatat.|
|T-OTA-07|Potongan ganda|Potongan yang sama dikirim dua kali; hash akhir tetap cocok.|



#### **Cara aman menguji kegagalan boot** 

Skenario T-OTA-05 memerlukan firmware yang sengaja dibuat gagal. Siapkan firmware itu sebagai varian yang jelas ditandai, misalnya dengan nomor versi yang memuat penanda -failtest, dan jangan pernah mengunggahnya ke registri yang dipakai untuk kampanye biasa. Pastikan juga papan dapat di- _flash_ ulang melalui antarmuka kabel sebelum skenario ini dijalankan, sehingga papan tetap dapat dipulihkan bila mekanisme _rollback_ ternyata belum bekerja. Ini satu-satunya pengaman yang Anda miliki pada percobaan pertama. 

#### **Keluaran bagian ini** 

Dokumen kontrak manifes OTA v1.0 sesuai Lampiran B; hasil/ota_status_T-OTA-01. log sampai T-OTA-07; hasil/registri_firmware.csv; dan satu diagram waktu kampanye OTA yang dibangkitkan gnuplot dari rekaman status. 

Teknologi IoT 5A & 5C 

30 

## **BAGIAN 11** 

# **Kelas 5C — Platform Cloud** 

## **11.1 Gambaran alur platform** 

Gambar 11.1 memperlihatkan alur data di dalam platform, dari pesan yang tiba di broker sampai PDF laporan. Dua hal penting pada gambar ini: pesan yang ditolak _tidak_ dibuang diam-diam melainkan masuk ke penyimpanan surat mati, dan pembangkit laporan membaca dari basis data, bukan dari aliran pesan langsung. 



<!-- Start of picture text -->
manifes dan potongan OTA ke perangkat<br>Dasbor<br>Ingestion Validasi skema Deduplikasi Basis data<br>Broker MQTT status, alarm, ke-<br>langganan, penguraian versi, tipe, rentang kunci msg_id telemetri + kejadian<br>majuan OTA<br>tidak sah<br>Agregasi Registri +<br>Surat mati<br>jendela waktu, server OTA<br>muatan utuh + alasan<br>per perangkat versi, hash, kampanye<br>Laporan PDF L A TEX gnuplot Statistik dan uji<br>berversi, bertanggal templat + nilai.tex .gp + .dat → PDF ringkasan, pembandingan<br><!-- End of picture text -->

**Gambar 11.1.** Alur data platform 5C. Pesan yang gagal validasi masuk ke penyimpanan surat mati beserta alasan penolakannya, bukan dibuang. Pembangkit laporan membaca dari basis data, sehingga laporan dapat dibangun ulang kapan pun atas periode yang sama. 

## **11.2 Penerimaan data** 

**Apa** Berlangganan topik telemetri, mengurai muatan, memvalidasinya terhadap skema, membuang duplikat, lalu menyimpannya. 

**Mengapa** Platform adalah satu-satunya tempat kebenaran data. Bila penerimaan menerima muatan yang salah bentuk atau menyimpan duplikat, seluruh statistik hilir menjadi tidak sah. 

- **Bagaimana** Berlangganan dengan pola berkartu-liar seperti pada Gambar 9.1. Validasi setiap muatan terhadap skema yang dideklarasikan, bukan dengan pemeriksaan _ad hoc_ di dalam kode. Buang duplikat dengan batasan keunikan di basis data atas pasangan device_id dan msg_id. 

- **Keluaran** Layanan penerimaan, berkas skema, tabel surat mati, dan penghitung: pesan diterima, ditolak, duplikat dibuang. 

- **Penilaian** Keempat penghitung dapat ditunjukkan; setiap penolakan punya alasan yang dapat dibaca; batasan keunikan ada di basis data, bukan hanya di kode. 

#### **Muatan tidak sah tidak boleh hilang tanpa jejak** 

Setiap muatan yang ditolak wajib disimpan utuh beserta alasan penolakan, penanda waktu, topik asal, dan versi skema yang diharapkan. Alasannya praktis: pada sesi integrasi, perbedaan tafsir kontrak antara 5A dan 5C akan muncul sebagai sekumpulan penolakan, dan tabel surat mati inilah yang memungkinkan kedua kelas menemukan penyebabnya dalam hitungan menit alih-alih jam. 

31 

BAGIAN 11. KELAS 5C — PLATFORM CLOUD 

## **11.3 Penyimpanan** 

**Apa** Menyimpan telemetri, kejadian, dan metadata perangkat dalam skema yang dapat dikueri untuk agregasi berjendela waktu. **Mengapa** Bentuk skema menentukan apakah statistik dan laporan dapat dibangkitkan dengan satu kueri atau memerlukan pengolahan di luar basis data. **Bagaimana** Pisahkan tabel telemetri bervolume tinggi dari tabel kejadian. Beri indeks pada device_ id dan penanda waktu. Simpan medan schema_version, mode, dan synthetic apa adanya, karena ketiganya diperlukan untuk menyaring data saat pelaporan. **Keluaran** Berkas definisi skema, skrip migrasi, dan contoh kueri agregasi. **Penilaian** Skema terdokumentasi; indeks ada dan dibenarkan; medan penyaring tersimpan. 

#### **Data sintetis wajib dapat disaring sampai akhir** 

Medan synthetic dan mode harus tersimpan di setiap baris, dan seluruh kueri laporan akhir wajib menyaringnya. Bila ketiga medan ini hilang di tengah jalan, tidak ada cara memisahkan data uji beban dari data pengukuran, dan laporan akhir menjadi tidak sah. Ini dinilai sebagai persoalan integritas data, bukan sebagai cacat teknis biasa. 

## **11.4 Dasbor pemantauan** 

Dasbor wajib menampilkan sekurang-kurangnya: 

- **D1.** Daftar perangkat terdaftar dengan tiga keadaan: daring, luring dengan pemberitahuan, luring karena hilang kontak (lihat Bagian 9). 

- **D2.** Versi firmware yang sedang berjalan pada setiap perangkat, diambil dari telemetri, bukan dari catatan unggahan. 

- **D3.** Deret waktu hasil inferensi terakhir per perangkat, dengan penyaring rentang waktu. 

- **D4.** Kemajuan kampanye OTA per perangkat: keadaan sekarang, jumlah potongan diterima, dan lama berada di keadaan itu. 

- **D5.** Penghitung kesehatan penerimaan: laju pesan masuk, laju penolakan, laju duplikat. 

- **D6.** Daftar alarm aktif dan riwayatnya. 

#### **Dasbor bukan sumber angka laporan** 

Angka pada laporan akhir berasal dari kueri yang tercatat terhadap basis data, bukan dari apa yang terlihat di dasbor. Dasbor adalah alat operasional; nilainya dapat berubah saat halaman dimuat ulang. Tangkapan layar dasbor hanya boleh masuk lampiran sebagai bukti antarmuka ada dan berfungsi. 

## **11.5 Pencegahan penyuntikan templat** 

#### **Data dari perangkat tidak pernah menjadi perintah** 

Nilai yang berasal dari muatan MQTT **tidak boleh** menjadi bagian dari skrip _shell_ , skrip gnuplot, maupun sumber L<sup>A</sup> TEX secara bebas. Perangkat yang salah konfigurasi, atau pihak yang menyamar sebagai perangkat, dapat mengirim nilai yang berisi perintah. Aturannya: 

- Nilai numerik dikonversi menjadi bilangan di sisi platform sebelum dipakai. Bila konversi gagal, baris itu ditolak ke surat mati. 

Teknologi IoT 5A & 5C 

32 

11.5. PENCEGAHAN PENYUNTIKAN TEMPLAT 

- Nilai teks seperti nama perangkat dibersihkan terhadap daftar karakter yang diizinkan, bukan terhadap daftar karakter yang dilarang. 

- Berkas data untuk gnuplot ditulis sebagai kolom angka. Judul dan label berasal dari metadata platform sendiri, bukan dari muatan perangkat. 

- Nilai yang masuk ke sumber L<sup>A</sup> TEX dilewatkan penyandi yang menetralkan karakter khusus L<sup>A</sup> TEX, dan dijalankan **tanpa** _shell escape_ . 

- Pembangkitan PDF dijalankan dengan hak akses terbatas dan dengan batas waktu, di direktori kerja tersendiri yang isinya dibuang setelah selesai. 

#### **Keluaran bagian ini** 

Sumber layanan penerimaan dan dasbor; berkas definisi skema basis data dan skrip migrasinya; berkas skema validasi muatan; kueri agregasi yang dipakai laporan, tersimpan sebagai berkas, bukan diketik ulang; dan hasil/penghitung_penerimaan.csv sebagai sumber data grafik gnuplot. 

Teknologi IoT 5A & 5C 

33 

## **BAGIAN 12** 

# **Kelas 5C — Statistik dan Laporan PDF Otomatis** 

## **12.1 Alur pembangkitan laporan** 

Gambar 12.1 memperlihatkan rantai dari kueri basis data sampai PDF bertanda tangan hash. Rantai ini wajib dapat dijalankan dengan satu perintah, tanpa campur tangan manusia, dan menghasilkan PDF yang identik bila dijalankan dua kali atas periode data yang sama. 



<!-- Start of picture text -->
1. Kueri 2. Agregasi 3. Statistik 4. gnuplot 5. Nilai ke L A TEX 6. pdflatex 7. Hash + arsip<br>periode, perangkat, jendela waktu, \newcommand SHA-256 PDF<br>ringkasan, uji, selang satu .gp per gambar tanpa shell escape<br>saring sintetis per perangkat per angka dan sumber<br>query/*.sql dat/*.dat hasil/stat.json gbr/*.pdf nilai.tex laporan.pdf * .sha256<br>Angka yang muncul di PDF hanya boleh berasal dari nilai.tex, dan nilai.tex hanya boleh dibangkitkan dari hasil/stat.json.<br>Tidak ada angka yang diketik langsung ke berkas .tex. Berkas gbr/*.pdf dan nilai.tex adalah masukan tahap 6.<br><!-- End of picture text -->

**Gambar 12.1.** Alur pembangkitan laporan PDF otomatis. Setiap tahap meninggalkan berkas perantara di baris bawah, sehingga setiap angka pada PDF dapat ditelusuri kembali ke kueri yang menghasilkannya. 

## **12.2 Statistik yang wajib dihitung** 

**Tabel 12.1.** Statistik wajib pada laporan otomatis 

|**Kelompok**|**Isi**|**Bentuk sajian**|
|---|---|---|
|Kesehatan penerimaan|Jumlah pesan diterima, ditolak, dan duplikat dibuang, per<br>perangkat dan per jam; laju penolakan sebagai proporsi|Tabel ringkas dan satu<br>grafik deret waktu|
|Ketersediaan perangkat|Proporsi waktu daring per perangkat; jumlah dan lama episode<br>luring|Tabel dan diagram batang|
|Sebaran hasil inferensi|Frekuensi setiap label per perangkat; untuk regresi, ringkasan<br>lima angka dan sebaran|Histogram atau diagram<br>kotak|
|Kelatenan ujung ke ujung|Selisih antara penanda waktu perangkat dan waktu terima plat-<br>form: median, p95, maksimum|Grafik distribusi kumulatif|
|Kampanye OTA|Per kampanye: jumlah perangkat sasaran, berhasil, gagal, _roll-_<br>_back_; lama rata-rata per keadaan|Tabel dan diagram waktu|
|Pembandingan<br>antarperangkat|Apakah sebaran hasil berbeda antarperangkat yang menjalankan<br>firmware sama|Uji dengan asumsinya<br>dinyatakan, beserta<br>ukuran efek|



#### **Aturan pelaporan uji statistik** 

## Bila laporan memuat uji hipotesis: 

1. Nyatakan hipotesis nol dan hipotesis alternatifnya dengan kalimat lengkap, bukan hanya nama ujinya. 

2. Nyatakan asumsi uji dan apakah asumsi itu diperiksa. Uji yang mengasumsikan kemandirian antarpengamatan tidak sah atas deret waktu yang berkorelasi tanpa penyesuaian; bila tidak disesuaikan, nyatakan keterbatasannya. 

3. Laporkan ukuran efek beserta selang kepercayaannya, bukan hanya nilai _p_ . Nilai _p_ tanpa ukuran 

34 

12.3. GRAFIK DENGAN GNUPLOT 

efek tidak memberi tahu apakah perbedaannya berarti dalam praktik. 

4. Nyatakan jumlah pembandingan yang dilakukan. Bila banyak, nyatakan bagaimana itu diperhitungkan. 

5. **Jangan menuliskan “signifikan” tanpa angka.** Dan jangan menyimpulkan tidak ada perbedaan dari nilai _p_ yang besar; yang dapat disimpulkan adalah bahwa data tidak cukup untuk mendeteksi perbedaan sebesar itu. 

## **12.3 Grafik dengan gnuplot** 

Seluruh gambar pada laporan otomatis dibangkitkan gnuplot [16] dari berkas .dat yang ditulis oleh tahap agregasi. Satu berkas .gp menghasilkan satu gambar, dan berkas .gp itu **tidak** memuat angka hasil; angka hanya ada di .dat. 

#### **gnuplot tidak tersedia di lingkungan penyusunan dokumen ini** 

Templat gnuplot pada Lampiran D **belum pernah dirender** , karena gnuplot tidak terpasang pada lingkungan tempat dokumen ini disusun dan tidak dapat dipasang di sana. Templat itu disusun mengikuti dokumentasi resmi, tetapi keluarannya belum diverifikasi secara visual. Mahasiswa wajib menjalankannya sendiri dan menyesuaikan bila ada perbedaan perilaku antarversi gnuplot. Status: **[PERLU VERIFIKASI]** pada tingkat keluaran visual. 

Ketentuan teknis grafik: 

- Terminal keluaran pdfcairo atau epslatex, bukan png, agar gambar tetap tajam pada cetakan. 

- Setiap sumbu memiliki label dan satuan. 

- Legenda muncul bila terdapat lebih dari satu deret. 

- Jangan memakai warna sebagai satu-satunya pembeda deret; bedakan juga dengan jenis garis atau penanda titik, agar grafik tetap terbaca pada cetakan hitam putih. 

- Rentang sumbu dinyatakan eksplisit bila pemotongan otomatis dapat menyesatkan, dan pemotongan itu disebutkan pada keterangan gambar. 

- Judul gambar ditulis di L<sup>A</sup> TEX melalui \caption, bukan di dalam berkas .gp, agar penomoran gambar konsisten. 

## **12.4 Penyisipan angka ke L**<sup>**A**</sup> **TEX** 

Tahap kelima pada Gambar 12.1 membangkitkan satu berkas nilai.tex yang berisi definisi perintah untuk setiap angka. Templat laporan memanggil perintah itu, dan tidak pernah memuat angka langsung. 

**Listing 12.1.** Contoh berkas nilai.tex hasil bangkitan. Angka bersifat ilustratif. 

|1|_% DIBANGKITKAN OLEH tools/bangkit_nilai.py -- JANGAN DIEDIT MANUAL._<br>|
|---|---|
|2|_% sumber : hasil/stat.json_|
|3|_% periode : 0000-00-00 .. 0000-00-00_|
|4|_% sha256 : <isi hash hasil/stat.json>_|
|5|\**newcommand**{\periodeAwal}{0000-00-00}|
|6|\**newcommand**{\periodeAkhir}{0000-00-00}|
|7|\**newcommand**{\jumlahPerangkat}{0}|
|8<br>9|\**newcommand**{\pesanDiterima}{0}<br>\**newcommand**{\pesanDitolak}{0}|
|10|\**newcommand**{\pesanDuplikat}{0}|
|11|\**newcommand**{\lajuPenolakan}{0,00}|
|12|\**newcommand**{\latensiMedian}{0}|
|13|\**newcommand**{\latensiPsembilanlima}{0}|
|14|\**newcommand**{\kampanyeOtaBerhasil}{0}|
|15|\**newcommand**{\kampanyeOtaRollback}{0}|



Teknologi IoT 5A & 5C 

35 

BAGIAN 12. KELAS 5C — STATISTIK DAN LAPORAN PDF OTOMATIS 

#### **Mengapa cara ini, bukan menyusun .tex dari templat teks** 

Dengan \newcommand, berkas templat laporan tetap berupa dokumen L<sup>A</sup> TEX yang sah dan dapat dikompilasi sendiri untuk pemeriksaan tata letak, dengan angka nol sebagai pengganti. Bila templat disusun dengan substitusi teks bebas, templat itu bukan lagi dokumen yang sah dan kesalahan tata letak baru terlihat saat pembangkitan berjalan. Cara ini juga membatasi tempat masuknya nilai dari luar ke satu berkas yang mudah diperiksa, yang berkaitan dengan pencegahan penyuntikan templat pada Bagian 11. 

## **12.5 Reproduktibilitas laporan** 

#### **Laporan yang sama harus dapat dibangun ulang** 

1. Rantai dijalankan dengan satu perintah, misalnya satu target make atau satu skrip, yang namanya tercantum di README. 

2. Periode data menjadi parameter perintah, bukan nilai yang tertanam di dalam kode. 

3. Keluaran memuat halaman metadata: periode data, waktu pembangkitan, versi perangkat lunak pembangkit, jumlah baris yang masuk perhitungan, dan hash hasil/stat.json. 

4. Hash SHA-256 PDF dicatat. Dua kali menjalankan atas periode yang sama harus menghasilkan statistik yang sama; bila hash PDF berbeda karena penanda waktu pembangkitan, nyatakan hal itu dan sertakan hash stat.json sebagai pembanding yang stabil. 

5. Seluruh berkas perantara disimpan, bukan dibuang setelah PDF jadi. 

#### **Keluaran bagian ini** 

laporan_otomatis/ berisi kueri, skrip agregasi dan statistik, berkas .gp, templat L<sup>A</sup> TEX, dan skrip pembangkit; satu PDF contoh hasil pembangkitan nyata beserta seluruh berkas perantaranya; dan README berisi perintah tunggal untuk menjalankan rantai. 

Teknologi IoT 5A & 5C 

36 

## **BAGIAN 13** 

# **Bersama — Kriteria Penerimaan dan Uji Integrasi** 

## **13.1 Definisi selesai** 

Satu pekerjaan dinyatakan selesai hanya bila ketiga hal berikut terpenuhi sekaligus. Dua dari tiga tidak cukup. 

- **S1. Berfungsi.** Perilaku yang diminta dapat didemonstrasikan ulang di hadapan penilai, bukan hanya pernah berhasil sekali. 

- **S2. Terbukti.** Ada berkas keluaran pengujian yang menunjukkannya, dan baris pada matriks pengujian Lampiran C terisi dengan nama berkas buktinya. 

- **S3. Terdokumentasi.** Ada bagian di laporan yang menjelaskan cara kerjanya dan keterbatasannya, dan setiap anggota kelompok dapat menjelaskannya pada sesi pertahanan. 

## **13.2 Kriteria penerimaan per kelas** 

#### **Kriteria penerimaan Kelas 5A** 

- **A1.** Kartu data lengkap untuk himpunan data yang dipakai, dengan hash berkas dan jumlah baris hasil hitungan sendiri. 

- **A2.** Protokol pembagian data sesuai Gambar 6.1, dengan manifes himpunan uji yang dibekukan sebelum penyetelan dimulai. 

- **A3.** Metrik dilaporkan dengan sebaran antar-lipatan, bukan satu angka, beserta garis dasar sebagai pembanding. 

- **A4.** Inferensi berjalan di papan, dengan selisih keluaran terhadap Python di bawah ambang yang telah dinyatakan sebelumnya, atas sekurang-kurangnya 100 vektor acuan. 

- **A5.** Waktu inferensi diukur sebagai sebaran dari sekurang-kurangnya 1000 pengulangan, dengan median, p95, dan maksimum. 

- **A6.** Telemetri terbit sesuai kontrak dan diterima platform tanpa penolakan skema. 

- **A7.** Klien OTA mengimplementasikan kesepuluh keadaan dan melewati T-OTA-01 sampai T-OTA07, termasuk dua skenario _rollback_ . 

- **A8.** Mode replay dan mode live keduanya dijalankan, dan batas klaim keduanya dinyatakan di laporan. 

#### **Kriteria penerimaan Kelas 5C** 

- **C1.** Penerimaan data memvalidasi terhadap skema yang dideklarasikan, dan setiap penolakan tercatat di surat mati beserta alasannya. 

- **C2.** Deduplikasi dibuktikan: jumlah baris tersimpan sama dengan jumlah pesan unik yang diterbitkan, dibuktikan dengan sesi yang sengaja diputus. 

- **C3.** Skema basis data terdokumentasi, dengan medan schema_version, mode, dan synthetic tersimpan dan dipakai menyaring. 

- **C4.** Dasbor menampilkan keenam butir D1 sampai D6 pada Bagian 11. 

- **C5.** Server OTA membangkitkan manifes sesuai kontrak, memotong biner, dan memantau kemajuan per perangkat. 

37 

BAGIAN 13. BERSAMA — KRITERIA PENERIMAAN DAN UJI INTEGRASI 

- **C6.** Statistik mencakup keenam kelompok pada Tabel 12.1. 

- **C7.** Laporan PDF dibangkitkan dengan satu perintah, memuat halaman metadata, dan dapat dibangun ulang atas periode yang sama. 

- **C8.** Pencegahan penyuntikan templat diterapkan dan diuji dengan muatan yang sengaja memuat karakter khusus. 

## **13.3 Uji integrasi ujung ke ujung** 



<!-- Start of picture text -->
I1. Kontrak 5A dan 5C membandingkan dokumen kontrak baris per baris. Satu muatan contoh<br>diperiksa silang diterbitkan 5A dan diurai 5C di hadapan kedua kelompok. Perbedaan tafsir dicatat<br>dan diselesaikan  sekarang , bukan nanti.<br>I2. Telemetri Papan nyata menerbitkan sekurang-kurangnya 30 menit telemetri kontinu.<br>ujung ke ujung Platform menyimpan tanpa penolakan. Jumlah pesan terbit dicatat di sisi 5A dan<br>dibandingkan dengan jumlah baris tersimpan di sisi 5C.<br>I3. Kampanye OTA 5C mengunggah firmware versi baru dan menjalankan kampanye. Perangkat mencapai<br>berhasil CONFIRMED. Dasbor menunjukkan versi baru. Telemetri berlanjut tanpa putus lebih<br>lama dari tenggat yang ditetapkan.<br>I4. Kampanye OTA Firmware bertanda uji-gagal dijalankan. Perangkat mencapai ROLLED_BACK dan<br>gagal + rollback kembali melayani telemetri dengan versi lama. Dasbor melaporkan kegagalan, bukan<br>menampilkan perangkat sebagai berhasil.<br>I5. Laporan PDF Rantai laporan dijalankan atas periode uji I2 sampai I4. PDF memuat angka yang<br>atas data nyata cocok dengan hitungan manual atas berkas .dat. Data sintetis tersaring keluar.<br>I6. Uji ketahanan Jaringan diputus di tengah sesi; broker dihentikan lalu dihidupkan; satu papan<br>dan pemulihan dimatikan paksa. Untuk setiap gangguan: catat apa yang terjadi, berapa lama<br>pemulihan, dan data apa yang hilang.<br><!-- End of picture text -->

**Gambar 13.1.** Urutan uji integrasi ujung ke ujung. Keenam tahap dijalankan berurutan; tahap berikutnya tidak dimulai sebelum tahap sebelumnya terbukti. 

#### **Berita acara integrasi** 

Setiap sesi integrasi menghasilkan satu berita acara yang memuat: tanggal dan peserta; nomor versi kontrak yang berlaku; pengenal perangkat yang dipakai; hash biner firmware yang berjalan; jumlah pesan terbit menurut 5A dan jumlah baris tersimpan menurut 5C beserta penjelasan selisihnya bila ada; daftar temuan beserta pihak yang menanganinya; dan daftar butir yang _belum_ selesai. Berita acara ditandatangani perwakilan kedua kelas dan menjadi lampiran laporan akhir kedua kelas. 

#### **Selisih jumlah pesan hampir selalu ada** 

Pada I2, jumlah pesan yang diterbitkan 5A dan jumlah baris yang tersimpan 5C hampir selalu tidak sama persis, karena QoS 0 pada telemetry/raw, duplikat yang dibuang pada QoS 1, dan pesan yang tiba setelah jendela pengamatan ditutup. Selisih itu bukan kegagalan. Yang dinilai adalah apakah kedua kelas dapat _menjelaskan_ selisihnya dengan angka, bukan apakah selisihnya nol. 

#### **Keluaran bagian ini** 

Matriks pengujian Lampiran C yang terisi penuh, dengan nama berkas bukti pada setiap baris; berita acara setiap sesi integrasi; dan rekaman mentah sesi I2 sampai I6. 

Teknologi IoT 5A & 5C 

38 

## **BAGIAN 14** 

# **Bersama — Milestone dan Linimasa** 

## **14.1 Linimasa delapan milestone** 

Gambar 14.1 memperlihatkan kedelapan milestone beserta jalur paralel kedua kelas. Perhatikan bahwa M2 adalah titik sinkronisasi pertama dan M8 titik sinkronisasi terakhir; di antara keduanya, kedua kelas bekerja paralel dengan bantuan tiruan masing-masing. 



<!-- Start of picture text -->
5A lingkungankartu dataRust kontrakOTA dibekukanMQTT + latih dan validasi inferensikuantisasi,di papan modeklien MQTT,replay klien OTA, rollback dokumentasimode live, laporanintegrasiakhirdan<br>M1 M2 M3 M4 M5 M6 M7 M8 waktu<br>5C basisbrokerdatauji, kontrakOTA dibekukanMQTT + ingestion,surat matiskema, dasborbasis data,awal penuh,dasboralarm serverregistriOTA, statistik,poran PDFla- laporanintegrasiakhirdan<br>Penyerahan tiruan dilakukan pada M2: penerbit tiruan 5A diserahkan ke 5C, dan broker uji 5C diserahkan ke 5A.<br>Setelah itu kedua jalur berjalan paralel sampai bertemu kembali di M8.<br><!-- End of picture text -->

**Gambar 14.1.** Linimasa delapan milestone. Bulatan berlatar jingga, yaitu M2 dan M8, adalah titik sinkronisasi wajib kedua kelas; kotak jingga pada kedua jalur menandai pekerjaan bersama pada kedua titik itu. 

## **14.2 Rincian setiap milestone** 

Tenggat setiap milestone ada pada Bagian 3 dan wajib diisi dosen. 

### **M1 — Penyiapan data dan lingkungan** 

- **5A** Ketiga himpunan data diunduh dan di- _hash_ ; kartu data selesai untuk himpunan data yang ditugaskan; lingkungan Rust dan rantai alat terpasang; satu program kosong berhasil di- _flash_ ke papan. 

- **5C** Broker MQTT berjalan dan dapat diakses; basis data terpasang; satu pelanggan pencatat mencetak pesan apa pun yang masuk; kerangka _repo_ dan _README_ siap. 

## **Bersama** 

Daftar device_id dan tenant ditetapkan dan didaftarkan. 

### **M2 — Pembekuan kontrak (titik sinkronisasi)** 

## **Bersama** 

Kontrak MQTT dan kontrak manifes OTA ditandatangani sebagai v1.0; penerbit tiruan 5A dan broker uji 5C diserahkan silang; satu muatan contoh diterbitkan dan berhasil diurai di hadapan kedua kelompok. 

#### **M2 adalah milestone yang paling sering diremehkan** 

Kelompok yang melewati M2 dengan kontrak yang masih kabur akan membayar mahal pada M5 dan M8, ketika perbedaan tafsir muncul sebagai ratusan penolakan skema yang penyebabnya harus dicari di dua basis kode sekaligus. Satu jam tambahan di M2 menghemat berjam-jam di M8. 

39 

BAGIAN 14. BERSAMA — MILESTONE DAN LINIMASA 

### **M3 — Model terlatih dan tervalidasi** 

- **5A** Manifes himpunan uji dibekukan dan di- _commit_ sebelum penyetelan; garis dasar dan model utama dilatih; metrik per lipatan tersimpan; gerbang G2 terlewati. 

- **5C** Penerimaan data memvalidasi skema dan menyimpan ke basis data; surat mati berfungsi; ketiga penghitung berjalan. 

### **M4 — Inferensi berjalan di papan** 

- **5A** Bobot diekspor otomatis ke Rust; inferensi berjalan di papan; 100 vektor acuan diuji dan selisihnya di bawah ambang; waktu inferensi terukur. 

- **5C** Skema basis data final; dasbor menampilkan daftar perangkat dan deret waktu; registri firmware dapat menerima unggahan. 

### **M5 — Telemetri ujung ke ujung** 

- **5A** Klien MQTT di papan menerbitkan sesuai kontrak, dengan pembatasan laju dan pesan wasiat; mode replay berjalan penuh. 

- **5C** Dasbor menampilkan ketiga keadaan perangkat dan alarm; deduplikasi dibuktikan dengan sesi yang sengaja diputus. 

## **Bersama** 

Uji I2 pada Gambar 13.1 dijalankan. 

**M6 — OTA berhasil, termasuk** **_rollback_** 

- **5A** Kesepuluh keadaan terimplementasi; T-OTA-01 sampai T-OTA-07 dijalankan dan dicatat. 

- **5C** Server OTA membangkitkan manifes, memotong biner, memantau kemajuan, dan mencatat riwayat kampanye. 

## **Bersama** 

Uji I3 dan I4 dijalankan. 

### **M7 — Laporan PDF otomatis** 

- **5C** Rantai kueri sampai PDF berjalan dengan satu perintah; keenam kelompok statistik terisi; halaman metadata ada; pencegahan penyuntikan templat diuji. 

- **5A** Mode live dijalankan dan didokumentasikan; data mentah untuk grafik laporan diserahkan. 

## **Bersama** 

Uji I5 dijalankan. 

### **M8 — Integrasi, pertahanan, dan laporan akhir (titik sinkronisasi)** 

## **Bersama** 

Uji I6 dijalankan; matriks pengujian terisi penuh; berita acara integrasi ditandatangani; laporan akhir kedua kelas diserahkan; sesi pertahanan teknis dilaksanakan dengan daftar pertanyaan Lampiran E. 

Teknologi IoT 5A & 5C 

40 

14.3. ATURAN KETIKA SATU MILESTONE TIDAK TERCAPAI 

## **14.3 Aturan ketika satu milestone tidak tercapai** 

#### **Milestone yang terlewat dilaporkan, bukan disembunyikan** 

Bila satu milestone tidak tercapai pada tenggatnya, kelompok wajib menyerahkan catatan singkat berisi: apa yang sudah berjalan, apa yang belum, apa penyebab yang teridentifikasi, dan rencana penanganan dengan tenggat baru yang diusulkan. Catatan semacam ini dinilai positif pada komponen rekayasa dan dokumentasi. Yang dinilai negatif adalah laporan kemajuan yang menyatakan sesuatu berjalan padahal belum, karena hal itu menghilangkan kesempatan memperbaiki selagi masih ada waktu, dan karena itu melanggar aturan integritas I3 pada Bagian 2. 

Teknologi IoT 5A & 5C 

41 

## **BAGIAN 15** 

# **Keluaran yang Diserahkan** 

## **15.1 Struktur arsip penyerahan** 

Satu arsip per kelompok, dengan nama IoT5_{KELAS}_{NO_KELOMPOK}_M{NO_MILESTONE}. zip. Struktur di dalamnya ditetapkan agar penilai dapat menemukan berkas yang sama di tempat yang sama pada setiap kelompok. 

### **15.1.1 Kelas 5A** 

**Listing 15.1.** Struktur arsip Kelas 5A 

1 <mark>IoT5_5A_<no>_M<n>/</mark> 2 <mark>README.md perintah build, versi alat, daftar isi arsip</mark> 3 <mark>data/</mark> 4 <mark>kartu_data_D<n>.md kartu data per himpunan data</mark> 5 <mark>checksums.sha256</mark> **<mark>hash</mark>** <mark>seluruh berkas yang diunduh</mark> 6 <mark>src/</mark> 7 <mark>muat.py praproses.py latih.py evaluasi.py</mark> 8 <mark>konfigurasi.yaml seluruh parameter, tidak tersebar di kode</mark> 9 <mark>tools/</mark> 10 <mark>ekspor_bobot.py pembangkit firmware/src/model.rs</mark> 11 <mark>buat_vektor_acuan.py</mark> 12 <mark>firmware/</mark> 13 <mark>Cargo.toml Cargo.lock versi crate tercatat</mark> 14 <mark>src/main.rs src/model.rs src/akuisisi.rs src/inferensi.rs</mark> 15 <mark>src/telemetri.rs src/ota.rs src/jaringan.rs</mark> 16 <mark>partisi.csv tata letak partisi A/B</mark> 17 <mark>hasil/</mark> 18 <mark>metrik_*.json metrik per lipatan</mark> 19 <mark>manifes_uji.json + manifes_uji.json.sha256</mark> 20 <mark>skor_per_lipatan.csv sumber data grafik gnuplot</mark> 21 <mark>vektor_acuan.csv uji_acuan_papan.csv</mark> 22 <mark>waktu_inferensi.csv</mark> 23 <mark>replay_hasil.csv live_rekaman.csv</mark> 24 <mark>ota_status_T-OTA-0*.log</mark> 25 <mark>lingkungan.txt versi Python dan seluruh pustaka</mark> 26 <mark>dok/</mark> 27 <mark>laporan.tex laporan.pdf referensi.bib</mark> 28 <mark>gnuplot/*.gp satu berkas per gambar</mark> 29 <mark>dat/*.dat berkas data tiap gambar</mark> 30 <mark>skema_pengkondisian.pdf</mark> 31 <mark>catatan_kalibrasi.md</mark> 32 <mark>kontrak/</mark> 33 <mark>kontrak_mqtt_v1.0.md kontrak_ota_v1.0.md</mark> 34 <mark>berita_acara_integrasi_*.md</mark> 

### **15.1.2 Kelas 5C** 

**Listing 15.2.** Struktur arsip Kelas 5C 

1 <mark>IoT5_5C_<no>_M<n>/</mark> 2 <mark>README.md perintah build dan perintah tunggal laporan</mark> 3 <mark>platform/</mark> 4 <mark>ingestion/ layanan langganan + penguraian</mark> 5 <mark>skema/muatan_v1.0.json skema validasi muatan</mark> 6 <mark>basisdata/skema.sql basisdata/migrasi/</mark> 7 <mark>dasbor/</mark> 8 <mark>ota_server/ registri, pembangkit manifes, pemotong biner</mark> 9 <mark>laporan_otomatis/</mark> 10 <mark>query/*.sql kueri agregasi, tersimpan sebagai berkas</mark> 

42 

15.2. ISI BERKAS README 

11 <mark>tools/agregasi.py tools/statistik.py tools/bangkit_nilai.py</mark> 12 <mark>gnuplot/*.gp</mark> 13 <mark>templat/laporan.tex templat/nilai_contoh.tex</mark> 14 <mark>jalankan.sh satu perintah untuk seluruh rantai</mark> 15 <mark>hasil/</mark> 16 <mark>penghitung_penerimaan.csv</mark> 17 <mark>surat_mati_contoh.csv muatan ditolak + alasan</mark> 18 <mark>stat.json + stat.json.sha256</mark> 19 <mark>dat/*.dat berkas data tiap gambar</mark> 20 <mark>gbr/*.pdf keluaran gnuplot</mark> 21 <mark>laporan_YYYYMMDD.pdf + .sha256</mark> 22 <mark>registri_firmware.csv</mark> 23 <mark>bukti_dedup.log sesi yang sengaja diputus</mark> 24 <mark>dok/</mark> 25 <mark>laporan.tex laporan.pdf referensi.bib</mark> 26 <mark>gnuplot/*.gp dat/*.dat</mark> 27 <mark>tangkapan_dasbor/ hanya sebagai bukti antarmuka</mark> 28 <mark>kontrak/</mark> 

29 <mark>kontrak_mqtt_v1.0.md kontrak_ota_v1.0.md</mark> 30 <mark>berita_acara_integrasi_*.md</mark> 

## **15.2 Isi berkas README** 

#### **README wajib memuat tujuh butir ini** 

1. Nama kelompok, kelas, nomor kelompok, dan daftar anggota beserta pembagian kerja yang sebenarnya. 

2. Perintah tunggal untuk mengompilasi laporan, dan perintah tunggal untuk menjalankan rantai pembangkit laporan (khusus 5C). 

3. Daftar versi: Python dan pustakanya, _crate_ Rust dan ESP-IDF, versi basis data, versi broker, versi gnuplot, versi distribusi TEX. 

4. Peta berkas keluaran ke angka di laporan: untuk setiap tabel dan gambar di laporan, berkas mana yang menjadi sumbernya. 

5. Daftar butir yang **belum** selesai, bila ada, dengan status terbuka. 

6. Daftar pernyataan bertanda **[PERLU VERIFIKASI]** yang muncul di laporan, beserta alasan mengapa verifikasi belum dapat dilakukan. 

7. Pernyataan bahwa arsip tidak memuat kredensial, token, maupun kunci privat. 

## **15.3 Peta keluaran per milestone** 

**Tabel 15.1.** Keluaran minimum yang diserahkan pada setiap milestone 

|**MS**|**Kelas**|**Keluaran minimum**|
|---|---|---|
|M1|5A|data/kartu_data_*.md,data/checksums.sha256, bukti<br>_flash_program kosong|
|M1|5C|Broker berjalan,basisdata/skema.sqlawal, log pelanggan<br>pencatat|
|M2|Keduanya|kontrak/kontrak_mqtt_v1.0.md,kontrak_ota_v1.0.md,<br>penerbit tiruan, broker uji|
|M3|5A|hasil/manifes_uji.json,hasil/metrik_*.json,|
|||hasil/skor_per_lipatan.csv,hasil/lingkungan.txt|



_bersambung_ 

Teknologi IoT 5A & 5C 

43 

BAGIAN 15. KELUARAN YANG DISERAHKAN 

_Tabel 15.1 (lanjutan)_ 

|**MS**|**Kelas**|**Keluaran minimum**|
|---|---|---|
|M3|5C|skema/muatan_v1.0.json,<br>hasil/surat_mati_contoh.csv,<br>hasil/penghitung_penerimaan.csv|
|M4|5A|firmware/src/model.rs+ pembangkitnya,<br>hasil/vektor_acuan.csv,hasil/uji_acuan_papan.csv,<br>hasil/waktu_inferensi.csv|
|M4|5C|basisdata/skema.sqlfinal, dasbor daftar perangkat, registri dapat<br>menerima unggahan|
|M5|5A|hasil/replay_hasil.csv, rekaman sesi telemetri 30 menit|
|M5|5C|hasil/bukti_dedup.log, dasbor tiga keadaan dan alarm|
|M5|Keduanya|Berita acara uji I2|
|M6|5A|hasil/ota_status_T-OTA-01.logsampaiT-OTA-07.log|
|M6|5C|hasil/registri_firmware.csv, riwayat kampanye termasuk<br>yang gagal|
|M6|Keduanya|Berita acara uji I3 dan I4|
|M7|5C|hasil/stat.json+ hash,hasil/gbr/*.pdf,<br>hasil/laporan_*.pdf+ hash, seluruh berkas perantara|
|M7|5A|hasil/live_rekaman.csv,dok/catatan_kalibrasi.md|
|M8|Keduanya|Matriks pengujian terisi penuh, berita acara uji I6, laporan akhir<br>dok/laporan.pdfbeserta seluruh sumbernya, arsip lengkap|



#### **Berkas data untuk setiap gambar wajib ikut diserahkan** 

Untuk setiap gambar pada laporan, arsip wajib memuat berkas .gp yang membangkitkannya **dan** berkas .dat yang menjadi sumber datanya. Gambar tanpa pasangan berkas ini dianggap tidak bersumber, dan angka yang dibacanya tidak diperhitungkan dalam penilaian. 

Teknologi IoT 5A & 5C 

44 

## **BAGIAN 16** 

# **Rubrik Penilaian** 

#### **Cara membaca rubrik** 

Bobot persentase di bawah adalah **usulan** dan wajib disahkan atau diubah dosen pada kolom [ISI BOBOT]. Setiap komponen dinilai pada empat tingkat. Tingkat dinilai dari _bukti yang diserahkan_ , bukan dari niat atau dari penjelasan lisan tanpa berkas pendukung. 

## **16.1 Komponen penilaian Kelas 5A** 

**Tabel 16.1.** Rubrik Kelas 5A 

|**Komponen**|**Bobot**|**Tingkat pencapaian**|
|---|---|---|
|Penyiapan dan dokumentasi<br>data|[20]|**4**Kartu data lengkap, hash ada, selisih terhadap<br>metadata laman ditemukan dan dijelaskan.<br>**3**Kartu data lengkap, hash ada, tanpa pemeriksaan<br>selisih.<br>**2**Kartu data sebagian; jumlah baris dikutip dari<br>laman, bukan dihitung.<br>**1**Tidak ada kartu data atau tidak ada hash.|
|Protokol validasi dan pence-<br>gahan kebocoran|[25]|**4**Protokol sesuai Gambar 6.1; validasi bersarang;<br>manifes uji dibekukan sebelum penyetelan, terbukti<br>dari urutan_commit_; penskalaan di dalam lipatan.<br>**3**Protokol benar dan manifes dibekukan, tetapi<br>penyetelan tidak bersarang.<br>**2**Pembagian menghormati kelompok, tetapi<br>penskalaan atau pemilihan fitur dilakukan sebelum<br>pembagian.<br>**1**Pembagian acak per baris.|
|Pemodelan dan pelaporan<br>metrik|[15]|**4**Garis dasar ada; metrik dengan sebaran per lipatan;<br>matriks kerancuan penuh atau sebaran residu; metrik<br>utama sesuai Tabel 5.2.<br>**3**Seperti 4 tetapi tanpa garis dasar pembanding.<br>**2**Hanya nilai rata-rata tanpa sebaran.<br>**1**Hanya akurasi, atau angka tanpa berkas sumber.|



_bersambung_ 

45 

BAGIAN 16. RUBRIK PENILAIAN 

_Tabel 16.1 (lanjutan)_ 

|**Komponen**|**Bobot**|**Tingkat pencapaian**|
|---|---|---|
|Inferensi di papan dan kese-<br>taraan|[20]|**4**Bobot dibangkitkan otomatis; 100 vektor acuan<br>diuji; ambang dinyatakan sebelum pengujian dan<br>dipenuhi; waktu inferensi sebagai sebaran dari_≥_<br>1000 pengulangan.<br>**3**Seperti 4, ambang dinyatakan setelah melihat hasil.<br>**2**Inferensi berjalan, pengujian vektor acuan kurang<br>dari 100 atau tanpa kasus batas.<br>**1**Inferensi berjalan tanpa pembuktian kesetaraan,<br>atau bobot disalin manual.|
|Firmware, MQTT, dan OTA|[20]|**4**Modul terpisah seperti Gambar 7.1; kesepuluh<br>keadaan OTA terimplementasi; T-OTA-01 sampai<br>T-OTA-07 lulus, termasuk kedua skenario_rollback_;<br>pembatasan laju dan pesan wasiat berfungsi.<br>**3**OTA berhasil dan satu skenario_rollback_terbukti.<br>**2**OTA berhasil,_rollback_belum terbukti.<br>**1**Telemetri berjalan, OTA belum berfungsi.|



## **16.2 Komponen penilaian Kelas 5C** 

**Tabel 16.2.** Rubrik Kelas 5C 

|**Komponen**|**Bobot**|**Tingkat pencapaian**|
|---|---|---|
|Penerimaan data dan keta-<br>hanan|[25]|**4**Validasi terhadap skema yang dideklarasikan; surat<br>mati memuat muatan utuh dan alasan; deduplikasi<br>dibuktikan dengan sesi yang sengaja diputus; ketiga<br>penghitung berjalan.<br>**3**Seperti 4, deduplikasi ada tetapi belum dibuktikan<br>dengan pengujian.<br>**2**Validasi_ad hoc_di dalam kode; penolakan dicatat<br>tanpa muatan.<br>**1**Muatan tidak sah dibuang tanpa jejak.|
|Penyimpanan dan dasbor|[20]|**4**Skema terdokumentasi dengan indeks yang<br>dibenarkan; medanschema_version,mode,<br>synthetictersimpan dan dipakai menyaring;<br>dasbor memenuhi D1–D6.<br>**3**Dasbor memenuhi lima dari enam butir.<br>**2**Dasbor menampilkan data tetapi tidak<br>membedakan tiga keadaan perangkat.<br>**1**Medan penyaring tidak tersimpan.|



_bersambung_ 

Teknologi IoT 5A & 5C 

46 

16.3. KOMPONEN BERSAMA 

_Tabel 16.2 (lanjutan)_ 

|**Komponen**|**Bobot**|**Tingkat pencapaian**|
|---|---|---|
|Server OTA dan registri|[15]|**4**Manifes sesuai kontrak; pemotongan dengan<br>pengendalian laju; kemajuan per perangkat<br>terpantau; perangkat mandek terdeteksi; riwayat<br>kampanye gagal tercatat.<br>**3**Kampanye berhasil terpantau; kegagalan tercatat<br>tanpa deteksi mandek.<br>**2**Manifes dan potongan terkirim tanpa pemantauan<br>kemajuan.<br>**1**Distribusi OTA belum berfungsi.|
|Statistik<br>dan<br>kecermatan<br>pelaporannya|[20]|**4**Keenam kelompok pada Tabel 12.1 terisi; uji<br>melaporkan hipotesis, asumsi, ukuran efek, dan<br>selang; jumlah pembandingan dinyatakan.<br>**3**Keenam kelompok terisi; uji melaporkan nilai _p_<br>dan ukuran efek tanpa pembahasan asumsi.<br>**2**Statistik deskriptif saja.<br>**1**Kata “signifikan” tanpa angka, atau kesimpulan<br>tanpa dasar.|
|Laporan otomatis dan repro-<br>duktibilitas|[20]|**4**Satu perintah; seluruh gambar dari gnuplot; angka<br>hanya darinilai.tex; halaman metadata ada;<br>pencegahan penyuntikan templat diterapkan dan<br>diuji; berkas perantara disimpan.<br>**3**Rantai berjalan satu perintah; pencegahan<br>penyuntikan diterapkan tetapi belum diuji.<br>**2**Rantai berjalan dengan beberapa langkah manual.<br>**1**Laporan disusun manual, atau angka diketik<br>langsung ke berkas.tex.|



## **16.3 Komponen bersama** 

**Tabel 16.3.** Komponen penilaian bersama kedua kelas 

|**Komponen**|**Bobot**|**Dasar penilaian**|
|---|---|---|
|Kualitas kontrak dan<br>kolaborasi|[ISI]|Kejelasan kontrak v1.0; apakah perubahan dikelola melalui usulan tertulis;<br>ketepatan penyerahan tiruan; kelengkapan berita acara integrasi.|
|Integritas pelaporan|[ISI]|Keterlacakan setiap angka ke berkas sumber; penandaan data ilustratif dan<br>sintetis; kejujuran melaporkan butir yang belum selesai; penandaan**[PERLU**<br>**VERIFIKASI]**yang tepat.|
|Mutu dokumen|[ISI]|Laporan L<sup>A</sup>TEX dapat dikompilasi ulang penilai; seluruh gambar dari gnuplot<br>dengan pasangan.gpdan.dat; sitasi lengkap termasuk atribusi himpunan<br>data.|
|Pertahanan teknis|[ISI]|Kemampuan setiap anggota menjelaskan kode dan keputusan rancangan kelom-<br>poknya, dengan pertanyaan pada Lampiran E.|



Teknologi IoT 5A & 5C 

47 

BAGIAN 16. RUBRIK PENILAIAN 

## **16.4 Pengurangan nilai** 

#### **Hal-hal yang mengurangi nilai secara langsung** 

- Laporan dalam format Word, DOC, atau DOCX, termasuk PDF hasil ekspornya: **dikembalikan tanpa dinilai** . 

- Gambar berupa tangkapan layar yang disajikan sebagai grafik hasil. 

- Angka kinerja tanpa berkas sumber yang dapat ditunjukkan. 

- Pernyataan bahwa suatu pekerjaan telah dilakukan padahal belum. 

- Kredensial, token, atau kunci privat yang ditemukan di dalam arsip atau riwayat _commit_ . 

- Data sintetis yang tercampur ke statistik laporan akhir tanpa penanda. 

- Anggota kelompok yang tidak dapat menjelaskan bagian kode yang menjadi tanggung jawabnya pada sesi pertahanan: pengurangan bersifat perorangan, bukan kelompok. 

Teknologi IoT 5A & 5C 

48 

## **BAGIAN 17** 

# **Keamanan, Kredensial, dan Integritas Teknis** 

## **17.1 Penanganan kredensial** 

#### **Tidak ada kredensial di dalam arsip yang diserahkan** 

Kata sandi, token, kunci privat, sertifikat klien, dan rahasia bersama **tidak pernah** ditulis di dalam sumber program, berkas konfigurasi yang diserahkan, tangkapan layar, maupun riwayat _commit_ . Yang diserahkan adalah berkas _contoh_ konfigurasi dengan nilai kosong atau nilai pengganti yang jelas bukan rahasia. 

Cara kerja yang diminta: 

1. Nilai rahasia dibaca dari variabel lingkungan atau dari berkas yang tercantum di .gitignore, bukan dari konstanta di dalam kode. 

2. Repositori memuat konfigurasi.contoh.yaml atau .env.contoh dengan nama setiap kunci dan nilai kosong. 

3. Pada firmware, kredensial Wi-Fi dan MQTT disuntikkan saat _build_ dari berkas lokal yang tidak diikutkan ke repositori. 

4. Sebelum menyerahkan arsip, jalankan pemeriksaan: cari pola kata sandi, token, dan kunci di seluruh berkas **dan** di riwayat _commit_ . 

5. Bila sebuah rahasia pernah ter- _commit_ , **menghapusnya pada commit berikutnya tidak cukup** . Rahasia itu harus dianggap bocor, diganti, dan kejadiannya dicatat di README. 

#### **Mengapa mengganti rahasia yang bocor, bukan menghapus jejaknya** 

Riwayat _commit_ dapat disalin oleh siapa pun yang pernah meng- _clone_ repositori, dan ada salinan di luar kendali Anda. Satu-satunya tindakan yang benar-benar menutup risiko adalah mengganti rahasianya. Melaporkan kejadian ini di README dinilai positif pada komponen integritas, bukan negatif. 

## **17.2 Pengamanan jalur OTA** 

Jalur OTA adalah jalur yang dapat mengubah perilaku perangkat dari jarak jauh. Ketentuan minimumnya: 

- Hash SHA-256 seluruh biner wajib diperiksa terhadap manifes sebelum slot ditandai dapat di- _boot_ . 

- Hak terbit ke topik ota/offer dan ota/chunk dibatasi hanya pada identitas server OTA. Perangkat **tidak** memiliki hak terbit ke kedua topik itu. 

- Nomor versi diperiksa monoton, sehingga penurunan versi tidak terjadi tanpa penanda eksplisit. 

- Bila broker mendukung TLS, jalur OTA memakainya. 

- Penandatanganan firmware dengan kunci asimetris adalah praktik yang lebih kuat daripada hash saja. Dalam penugasan ini hal itu **tidak diwajibkan** , karena pengelolaan kunci yang benar menuntut infrastruktur di luar lingkup satu semester. Kelompok yang menerapkannya mendapat nilai tambah pada komponen rekayasa, dengan syarat kuncinya tidak pernah masuk repositori. 

49 

BAGIAN 17. KEAMANAN, KREDENSIAL, DAN INTEGRITAS TEKNIS 

#### **Batas klaim keamanan** 

Dokumen ini **tidak** menyatakan bahwa sistem yang dibangun mengikuti ketentuan ini akan aman untuk dipasang di lingkungan produksi. Yang diajarkan adalah serangkaian praktik dasar yang mencegah kesalahan paling umum. Penilaian keamanan yang sebenarnya menuntut pemodelan ancaman dan pengujian yang berada di luar lingkup penugasan ini. 

## **17.3 Integritas berkas** 

**Tabel 17.1.** Berkas yang wajib memiliki hash SHA-256 

|**Berkas**|**Kelas**|**Mengapa**|
|---|---|---|
|Setiap arsip himpunan data yang<br>diunduh|5A|Membuktikan data yang dipakai tidak berubah di tengah pengerjaan.|
|manifes_uji.json|5A|Membuktikan himpunan uji dibekukan sebelum penyetelan.|
|Berkas bobot hasil ekspor|5A|Mengaitkan firmware tertentu dengan model tertentu.|
|Biner firmware setiap versi|Keduanya|Dasar verifikasi OTA dan dasar penelusuran versi mana yang diuji.|
|stat.json|5C|Memberi pembanding stabil ketika hash PDF berbeda karena penanda<br>waktu.|
|PDF laporan otomatis|5C|Mengaitkan satu PDF dengan satu periode data tertentu.|



## **17.4 Perlindungan platform terhadap masukan tidak terpercaya** 

Ringkasan aturan yang rinciannya ada pada Bagian 11: 

1. Setiap muatan dianggap tidak terpercaya sampai lulus validasi skema. 

2. Nilai numerik dikonversi menjadi bilangan sebelum dipakai; kegagalan konversi berarti penolakan. 

3. Nilai teks dibersihkan terhadap daftar karakter yang diizinkan. 

4. Data dari perangkat **tidak pernah** menjadi skrip _shell_ , skrip gnuplot, maupun sumber L<sup>A</sup> TEX bebas. 

5. Pembangkitan PDF dijalankan tanpa _shell escape_ , dengan batas waktu, di direktori kerja tersendiri. 

6. Ukuran muatan dibatasi, dan muatan yang melampaui batas ditolak ke surat mati, bukan diproses sebagian. 

## **17.5 Pernyataan integritas pada laporan akhir** 

#### **Halaman pernyataan wajib ada di laporan akhir** 

Laporan akhir kedua kelas wajib memuat satu halaman pernyataan yang ditandatangani seluruh anggota kelompok, berisi lima butir berikut: 

1. Pembagian kerja yang sebenarnya di antara anggota, bukan pembagian yang ideal. 

2. Pernyataan bahwa seluruh angka kinerja pada laporan berasal dari pengujian yang tercatat, dengan berkas sumbernya tercantum. 

3. Daftar pekerjaan yang **belum** selesai, bila ada. 

4. Daftar pernyataan bertanda **[PERLU VERIFIKASI]** beserta alasannya. 

5. Pernyataan bahwa arsip tidak memuat kredensial maupun kunci privat, dan bila pernah ada rahasia yang ter- _commit_ , bahwa rahasia itu telah diganti. 

Pernyataan ini bukan formalitas administratif. Butir ketiga dan keempat adalah komponen yang 

Teknologi IoT 5A & 5C 

50 

17.5. PERNYATAAN INTEGRITAS PADA LAPORAN AKHIR 

dinilai: laporan yang jujur tentang batasnya sendiri mendapat nilai lebih tinggi daripada laporan yang menyajikan pekerjaan setengah selesai sebagai pekerjaan utuh. 

Teknologi IoT 5A & 5C 

51 

## **LAMPIRAN A** 

# **Kontrak Topik dan Muatan MQTT** 

#### **Status lampiran ini** 

Lampiran ini adalah **rancangan dasar** kontrak. Kedua kelas menyalinnya ke berkas kontrak/ kontrak_mqtt_v1.0.md di repositori masing-masing, mengisi nilai yang masih terbuka, menyepakatinya, lalu membekukannya pada Milestone M2. Setelah dibekukan, berkas di repositori itulah yang berlaku, dan lampiran ini menjadi rujukan asal. 

## **A.1 Pola topik** 

iot5/{tenant}/{device_id}/{kategori}/{subtopik} 

**Tabel A.1.** Komponen pola topik 

|**Komponen**|**Bentuk**|**Keterangan**|
|---|---|---|
|iot5|tetap|Awalan tetap seluruh mata kuliah.|
|{tenant}|huruf kecil, angka, tanda<br>hubung|Pengenal kelompok atau pasangan kelompok. Ditetapkan dosen pada M1.|
|{device_id}|huruf kecil, angka, tanda<br>hubung, panjang tetap|Unik per papan, tidak dipakai ulang. Disarankan memuat nomor kelompok<br>dan nomor papan.|
|{kategori}|salah satu dari<br>telemetry,event,<br>ota,state|Tidak boleh ada kategori lain tanpa usulan perubahan.|
|{subtopik}|lihat Tabel A.2|Tetap per kategori.|



**Tabel A.2.** Daftar topik lengkap 

|**Subtopik**|**Terbit**|**QoS**|**Retained**|**Laju maksimum**|
|---|---|---|---|---|
|telemetry/inference|5A|1|tidak|[ISI, mis.<br>1/detik]|
|telemetry/raw|5A|0|tidak|[ISI, mis.<br>10/detik]|
|telemetry/health|5A|1|tidak|[ISI, mis.<br>1/menit]|
|event/alarm|5A|1|tidak|dipicu kejadian, dengan jeda minimum[ISI]|
|ota/status|5A|1|tidak|dipicu transisi keadaan|
|ota/ack|5A|1|tidak|satu per potongan|
|ota/offer|5C|1|tidak|dipicu kampanye|
|ota/chunk|5C|1|tidak|[ISI, mis.<br>20/detik]|
|state/online|5A|1|**ya**|saat sambung dan putus|



## **A.2 Medan muatan bersama** 

Seluruh muatan berformat JSON UTF-8 dan wajib memuat medan berikut. 

## **A.3 Muatan per topik** 

52 

A.3. MUATAN PER TOPIK 

**Tabel A.3.** Medan wajib pada setiap muatan 

|**Medan**|**Tipe**|**Keterangan**|
|---|---|---|
|schema_version|string|Versi kontrak, mis. "1.0". Penerima menolak versi tidak dikenal dan mencatat<br>penolakan.|
|device_id|string|Sama dengan komponen topik. Diulang di muatan agar pesan tetap dapat<br>ditelusuri setelah dicatat terpisah dari topiknya.|
|msg_id|string|Unik per perangkat. Kunci deduplikasi. Disarankan gabungan penanda waktu<br>dan penghitung monoton.|
|ts|string|Penanda waktu UTC format ISO 8601 dengan zona eksplisit,<br>mis.<br>"2027-01-15T08:30:00Z".|
|ts_sync|boolean|false bila jam perangkat belum tersinkronisasi. Platform wajib memakai<br>waktu terima untuk baris dengan nilaifalse.|
|uptime_ms|integer|Lama perangkat hidup dalam milidetik. Dipakai ketika ts_sync bernilai<br>false.|
|fw_version|string|Versi firmware yang sedang berjalan.|
|mode|string|"replay"atau"live".|
|synthetic|boolean|true hanya untuk penerbit tiruan dan uji beban. Platform wajib mengecua-<br>likannya dari statistik laporan akhir.|



## **A.3.1 telemetry/inference** 

**Listing A.1.** Muatan telemetry/inference. Seluruh angka bersifat ilustratif. 

1 <mark>{</mark> 2 <mark>"schema_version": "1.0",</mark> 3 <mark>"device_id": "g01-b01",</mark> 4 <mark>"msg_id": "g01-b01-000000001",</mark> 5 <mark>"ts": "2027-01-15T08:30:00Z",</mark> 6 <mark>"ts_sync":</mark> **<mark>true</mark>** <mark>,</mark> 7 <mark>"uptime_ms": 0,</mark> 8 <mark>"fw_version": "0.0.0",</mark> 9 <mark>"mode": "replay",</mark> 10 <mark>"synthetic":</mark> **<mark>false</mark>** <mark>,</mark> 11 12 <mark>"model_id": "P2-v1",</mark> 13 <mark>"model_sha256": "<isi hash berkas bobot>",</mark> 14 <mark>"tugas": "klasifikasi",</mark> 15 <mark>"label": "etanol",</mark> 16 <mark>"label_idx": 0,</mark> 17 <mark>"skor": [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],</mark> 18 <mark>"nilai":</mark> **<mark>null</mark>** <mark>,</mark> 19 <mark>"nilai_satuan":</mark> **<mark>null</mark>** <mark>,</mark> 20 <mark>"latensi_inferensi_us": 0,</mark> 21 <mark>"sumber_cuplikan": "D2:batch08:baris00000"</mark> 22 <mark>}</mark> 

Untuk tugas regresi, medan label dan skor bernilai null, dan medan nilai memuat objek konsentrasi per gas dengan nilai_satuan bernilai "ppm". 

## **A.3.2 telemetry/raw** 

**Listing A.2.** Muatan telemetry/raw. Ilustratif. 

1 <mark>{</mark> 2 <mark>"schema_version": "1.0",</mark> 3 <mark>"device_id": "g01-b01",</mark> 4 <mark>"msg_id": "g01-b01-000000002",</mark> 5 <mark>"ts": "2027-01-15T08:30:00Z",</mark> 6 <mark>"ts_sync":</mark> **<mark>true</mark>** <mark>, "uptime_ms": 0, "fw_version": "0.0.0",</mark> 7 <mark>"mode": "live", "synthetic":</mark> **<mark>false</mark>** <mark>,</mark> 

Teknologi IoT 5A & 5C 

53 

LAMPIRAN A. KONTRAK TOPIK DAN MUATAN MQTT 

8 9 <mark>"kanal": ["s00","s01","s02","s03"],</mark> 10 <mark>"nilai_adc": [0, 0, 0, 0],</mark> 11 <mark>"nilai_satuan": "LSB",</mark> 12 <mark>"resistansi_kohm": [0.0, 0.0, 0.0, 0.0],</mark> 13 <mark>"suhu_c":</mark> **<mark>null</mark>** <mark>,</mark> 14 <mark>"kelembapan_rh":</mark> **<mark>null</mark>** <mark>,</mark> 15 <mark>"catatan": "Daftar kanal wajib tetap selama satu sesi."</mark> 16 <mark>}</mark> 

## **A.3.3 telemetry/health** 

Medan tambahan: heap_bebas_byte, rssi_dbm, reconnect_count, publish_gagal_ count, reset_reason, slot_aktif. 

## **A.3.4 event/alarm** 

Medan tambahan: jenis (string, nilai yang diizinkan disepakati pada M2), tingkat ("info", "peringatan", "kritis"), nilai_pemicu, ambang, dan pesan (teks pendek, wajib dibersihkan platform sebelum ditampilkan). 

## **A.3.5 state/online** 

**Listing A.3.** Muatan state/online, diterbitkan _retained_ . Ilustratif. 

1 <mark>{</mark> 2 <mark>"schema_version": "1.0",</mark> 3 <mark>"device_id": "g01-b01",</mark> 4 <mark>"msg_id": "g01-b01-state-000000001",</mark> 5 <mark>"ts": "2027-01-15T08:30:00Z",</mark> 6 <mark>"ts_sync":</mark> **<mark>true</mark>** <mark>, "uptime_ms": 0, "fw_version": "0.0.0",</mark> 7 <mark>"mode": "live", "synthetic":</mark> **<mark>false</mark>** <mark>,</mark> 8 9 <mark>"status": "online",</mark> 10 <mark>"alasan": "boot",</mark> 11 <mark>"slot_aktif": "A"</mark> 12 <mark>}</mark> 

Pesan wasiat yang didaftarkan ke broker memakai muatan yang sama dengan "status": "offline" dan "alasan": "will". Perangkat yang berhenti secara terkendali menerbitkan sendiri "status": "offline" dengan "alasan": "shutdown" sebelum memutus sambungan. Dengan begitu ketiga keadaan pada Bagian 9 dapat dibedakan. 

## **A.4 Aturan validasi di sisi platform** 

- **V1.** Muatan yang bukan JSON sah ditolak ke surat mati dengan alasan json_tidak_sah. 

- **V2.** schema_version yang tidak dikenal ditolak dengan alasan versi_tidak_dikenal. 

- **V3.** Medan wajib yang hilang ditolak dengan alasan medan_hilang beserta nama medannya. 

- **V4.** Tipe yang tidak sesuai ditolak dengan alasan tipe_salah. 

- **V5.** device_id di muatan yang berbeda dengan device_id di topik ditolak dengan alasan id_ tidak_cocok. 

- **V6.** Muatan yang melampaui ukuran maksimum [ISI, mis. 4096 byte] ditolak dengan alasan terlalu_besar, tanpa diproses sebagian. 

- **V7.** msg_id yang sudah ada untuk device_id yang sama dibuang sebagai duplikat, dicatat pada penghitung duplikat, bukan dicatat sebagai penolakan. 

Teknologi IoT 5A & 5C 

54 

A.5. RIWAYAT VERSI KONTRAK 

- **V8.** Nilai numerik di luar rentang yang disepakati disimpan tetapi ditandai di_luar_rentang, agar tidak hilang sekaligus tidak mencemari statistik. 

## **A.5 Riwayat versi kontrak** 

|**Versi**|**Tanggal**|**Disetujui oleh**|**Perubahan**|
|---|---|---|---|
|1.0|[ISI]|[5A]/[5C]|Versi awal, dibekukan pada M2.|



Teknologi IoT 5A & 5C 

55 

## **LAMPIRAN B** 

# **Kontrak Manifes dan Protokol OTA** 

#### **Status lampiran ini** 

Seperti Lampiran A, lampiran ini adalah rancangan dasar yang disalin ke kontrak/kontrak_ ota_v1.0.md, dilengkapi, disepakati, dan dibekukan pada Milestone M2. 

## **B.1 Manifes OTA** 

Manifes diterbitkan 5C ke ota/offer perangkat sasaran. Perangkat menolak manifes yang tidak memenuhi seluruh pemeriksaan pada Bagian B ini, dan menerbitkan alasan penolakan ke ota/status. 

**Listing B.1.** Manifes OTA. Seluruh nilai bersifat ilustratif. 

1 <mark>{</mark> 2 <mark>"schema_version": "1.0",</mark> 3 <mark>"campaign_id": "ota-0000-01",</mark> 4 <mark>"device_id": "g01-b01",</mark> 5 <mark>"ts": "2027-01-15T08:30:00Z",</mark> 6 7 <mark>"fw_version": "0.0.0",</mark> 8 <mark>"fw_version_code": 0,</mark> 9 <mark>"fw_sha256": "<isi hash biner firmware>",</mark> 10 <mark>"fw_size_byte": 0,</mark> 11 12 <mark>"chunk_size_byte": 0,</mark> 13 <mark>"chunk_count": 0,</mark> 14 <mark>"chunk_encoding": "base64",</mark> 15 16 <mark>"min_fw_version_code": 0,</mark> 17 <mark>"allow_downgrade":</mark> **<mark>false</mark>** <mark>,</mark> 18 19 <mark>"timeout_unduh_s": 0,</mark> 20 <mark>"timeout_self_test_s": 0,</mark> 21 22 <mark>"catatan": "Nilai nol adalah penanda bahwa angka belum ditetapkan."</mark> 23 <mark>}</mark> 

**Tabel B.1.** Medan manifes dan pemeriksaannya di sisi perangkat 

|**Medan**|**Pemeriksaan wajib di perangkat**|
|---|---|
|campaign_id|Disimpan dan diulang pada setiap pesanota/statusdanota/ack, agar platform dapat<br>memisahkan kampanye yang bertumpang tindih.|
|fw_version_code|Harus lebih besar dari versi yang sedang berjalan, kecualiallow_downgradebernilai<br>true. Bila tidak: FAILED dengan alasanversi_turun.|
|fw_sha256|Dicocokkan setelah seluruh potongan tertulis, sebelum slot ditandai dapat di-_boot_. Bila tidak<br>cocok: FAILED dengan alasanhash_tidak_cocok.|
|fw_size_byte|Harus muat di slot pasif. Bila tidak: FAILED dengan alasanukuran_melebihi_slot,<br>tanpa menghapus slot pasif.|
|chunk_count|Jumlah potongan yang diterima harus tepat sama. Bila kurang sampai tenggat: FAILED<br>dengan alasanunduh_tidak_lengkap.|
|min_fw_version_code|Versi yang sedang berjalan harus tidak lebih rendah dari nilai ini; dipakai bila ada versi yang<br>tidak boleh dilewati dalam rangkaian pembaruan.|
|timeout_unduh_s|Pewaktu dimulai saat masuk DOWNLOADING.|
|timeout_self_test_s|Pewaktu dimulai saat masuk SELF_TEST. Habisnya pewaktu memicu ROLLED_BACK.|



56 

B.2. MUATAN POTONGAN 

## **B.2 Muatan potongan** 

**Listing B.2.** Muatan ota/chunk. Ilustratif. 

1 <mark>{</mark> 2 <mark>"schema_version": "1.0",</mark> 3 <mark>"campaign_id": "ota-0000-01",</mark> 4 <mark>"device_id": "g01-b01",</mark> 5 <mark>"seq": 0,</mark> 6 <mark>"total": 0,</mark> 7 <mark>"data": "<potongan biner tersandi base64>",</mark> 8 <mark>"chunk_sha256": "<isi hash potongan ini>"</mark> 9 <mark>}</mark> 

#### **Penulisan potongan wajib idempoten** 

Karena topik ota/chunk memakai QoS 1, potongan yang sama dapat tiba dua kali. Perangkat wajib menulis potongan ke _offset_ yang dihitung dari seq dan chunk_size_byte, bukan ke posisi penulisan berjalan. Dengan begitu potongan ganda menimpa dirinya sendiri tanpa merusak hasil. Pendekatan "tulis berurutan sesuai pesan yang tiba" akan rusak pada duplikat dan pada kedatangan tidak berurutan, dan ini diuji pada T-OTA-07. 

## **B.3 Muatan status dan konfirmasi** 

**Listing B.3.** Muatan ota/status. Ilustratif. 

1 <mark>{</mark> 2 <mark>"schema_version": "1.0",</mark> 3 <mark>"device_id": "g01-b01",</mark> 4 <mark>"msg_id": "g01-b01-ota-000000001",</mark> 5 <mark>"ts": "2027-01-15T08:30:00Z",</mark> 6 <mark>"ts_sync":</mark> **<mark>true</mark>** <mark>, "uptime_ms": 0,</mark> 7 <mark>"campaign_id": "ota-0000-01",</mark> 8 9 <mark>"state": "DOWNLOADING",</mark> 10 <mark>"state_sebelumnya": "OFFERED",</mark> 11 <mark>"alasan":</mark> **<mark>null</mark>** <mark>,</mark> 12 <mark>"chunk_diterima": 0,</mark> 13 <mark>"chunk_total": 0,</mark> 14 <mark>"fw_version_berjalan": "0.0.0",</mark> 15 <mark>"fw_version_sasaran": "0.0.0",</mark> 16 <mark>"slot_aktif": "A",</mark> 17 <mark>"slot_sasaran": "B"</mark> 18 <mark>}</mark> 

Muatan ota/ack memuat campaign_id, seq, diterima (boolean), dan chunk_hash_ cocok (boolean). Pengiriman konfirmasi per potongan dapat dikumpulkan menjadi satu pesan per sekumpulan potongan bila laju konfirmasi membebani jaringan; keputusan itu dicatat di kontrak beserta ukuran kumpulannya. 

## **B.4 Uji mandiri setelah boot** 

#### **Isi minimum uji mandiri** 

Firmware baru wajib melewati ketiga pemeriksaan berikut sebelum menerbitkan CONFIRMED. Bila salah satu gagal, firmware menerbitkan ROLLED_BACK dengan alasan self_test_gagal lalu memicu pemulihan slot lama. 

1. **Perangkat keras terbaca.** Sekurang-kurangnya satu pembacaan dari pengubah analog ke digital 

Teknologi IoT 5A & 5C 

57 

LAMPIRAN B. KONTRAK MANIFES DAN PROTOKOL OTA 

**Tabel B.2.** Nilai medan state dan alasan yang diizinkan 

|**state**|**Kapan diterbitkan**|**Nilai alasan yang mungkin**|
|---|---|---|
|IDLE|Saat_boot_dan setelah<br>kampanye selesai|null,kampanye_selesai,kampanye_dibatalkan|
|OFFERED|Manifes diterima dan<br>sedang diperiksa|null|
|DOWNLOADING|Pemeriksaan manifes<br>lulus|null|
|VERIFYING|Seluruh potongan<br>diterima|null|
|READY_TO_BOOT|Hash cocok, slot<br>ditandai|null|
|REBOOTING|Tepat sebelum_restart_|null|
|SELF_TEST|Setelah_boot_pertama<br>dari slot baru|null|
|CONFIRMED|Uji mandiri lulus|null,rollback_selesai|
|FAILED|Kegagalan sebelum_boot_|manifes_tidak_sah, versi_turun, ukuran_melebihi_<br>slot,<br>unduh_tidak_lengkap,<br>hash_tidak_cocok,<br>tulis_flash_gagal|
|ROLLED_BACK|Kegagalan setelah_boot_|self_test_gagal,<br>self_test_timeout,<br>boot_gagal_<br>watchdog|



## berhasil dan nilainya berada di dalam rentang yang wajar. 

2. **Inferensi benar.** Satu vektor acuan yang ditanam di dalam firmware dijalankan, dan keluarannya sama dengan keluaran acuan yang juga ditanam. Inilah yang menangkap kasus firmware yang berjalan tetapi memuat bobot yang rusak. 

3. **Jaringan terbentuk.** Sambungan Wi-Fi dan MQTT terbentuk, dan satu pesan berhasil diterbitkan. Tanpa pemeriksaan ini, firmware yang tidak dapat tersambung tidak akan pernah dapat melaporkan kegagalannya sendiri, dan hanya pengawas waktu yang dapat menyelamatkannya. 

## **B.5 Tata letak slot** 



<!-- Start of picture text -->
slot A — AKTIF slot B — PASIF<br>nvs<br>bootloader tabel partisi otadata firmware yang sedang berjalan; sasaran penulisan OTA; berkas data<br>tidak pernah ditimpa dihapus saat unduhan dimulai<br><!-- End of picture text -->

Setelah CONFIRMED, peran A dan B bertukar: slot B menjadi aktif, dan slot A menjadi sasaran OTA berikutnya. Ukuran setiap partisi **tidak** dicantumkan di sini karena bergantung pada kapasitas flash papan. Mahasiswa menetapkannya sendiri 

mengacu dokumentasi tabel partisi resmi [8], lalu mencatatnya di firmware/partisi.csv. 

**Gambar B.1.** Tata letak slot firmware A/B. Slot aktif tidak pernah ditimpa, sehingga selalu ada firmware yang diketahui dapat berjalan. 

## **B.6 Riwayat versi kontrak** 

|**Versi**|**Tanggal**|**Disetujui oleh**|**Perubahan**|
|---|---|---|---|
|1.0|[ISI]|[5A]/[5C]|Versi awal, dibekukan pada M2.|



Teknologi IoT 5A & 5C 

58 

## **LAMPIRAN C** 

# **Matriks Pengujian** 

#### **Cara memakai matriks ini** 

Kolom **Bukti** diisi dengan **nama berkas** yang memuat hasil pengujian, bukan dengan tanda centang. Kolom **Status** diisi LULUS, GAGAL, atau BELUM. Baris yang berstatus GAGAL tetap diserahkan beserta buktinya; kegagalan yang terdokumentasi dinilai, kegagalan yang disembunyikan tidak. 

## **C.1 Pengujian Kelas 5A** 

**Tabel C.1.** Matriks pengujian Kelas 5A 

|**Kode**|**Yang diuji**|**Bukti**|**Status**|
|---|---|---|---|
|T-DAT-01|Hash setiap berkas unduhan cocok<br>pada dua kali pemeriksaan|data/checksums.<br>sha256||
|T-DAT-02|Jumlah baris atau seri waktu hasil<br>hitungan sendiri, dan selisihnya<br>terhadap metadata laman|data/kartu_data_<br>*<sup>.md</sup>||
|T-DAT-03|Distribusi kelas atau sebaran target,<br>termasuk kelas paling jarang|data/kartu_data_<br>*<sup>.md</sup>||
|T-VAL-01|Pembagian data tidak menempatkan<br>satu kelompok di kedua sisi|hasil/manifes_<br>uji.json||
|T-VAL-02|Manifes uji di-_commit_sebelum_commit_<br>penyetelan pertama|riwayat_commit_||
|T-VAL-03|Parameter penskalaan dihitung hanya<br>dari lipatan latih|src/praproses.py<br>+ uji unit||
|T-VAL-04|Hasil dapat diulang dengan_seed_yang<br>sama|hasil/metrik_*.<br>jsondua jalan||
|T-MOD-01|Garis dasar dilatih dan dibandingkan|hasil/skor_per_<br>lipatan.csv||
|T-MOD-02|Metrik per lipatan tersimpan, bukan<br>hanya rata-rata|hasil/skor_per_<br>lipatan.csv||
|T-MOD-03|Ukuran bobot dan penyangga kerja di<br>bawah anggaran yang dinyatakan|keluarantools/<br>ekspor_bobot.py||
|T-INF-01|100 vektor acuan, selisih keluaran<br>papan terhadap Python di bawah<br>ambang|hasil/uji_acuan_<br>papan.csv||
|T-INF-02|Kasus batas disertakan: nilai ekstrem<br>dan kelas paling jarang|hasil/vektor_<br>acuan.csv||
|T-INF-03|Waktu inferensi dari_≥_1000|hasil/waktu_||
||pengulangan: median, p95, maksimum|inferensi.csv||



_bersambung_ 

59 

LAMPIRAN C. MATRIKS PENGUJIAN 

_Tabel C.1 (lanjutan)_ 

|**Kode**|**Yang diuji**|**Bukti**|**Status**|
|---|---|---|---|
|T-MQTT-01|Muatan terbit lolos validasi skema<br>platform tanpa penolakan|hasil/<br>penghitung_<br>penerimaan.csv<br>dari 5C||
|T-MQTT-02|Pembatasan laju ditegakkan di<br>perangkat|rekaman laju terbit||
|T-MQTT-03|Pesan wasiat terbit saat sambungan<br>terputus paksa|rekaman broker||
|T-MQTT-05|Perangkat menandaits_syncpalsu<br>bila jam belum sinkron|rekaman telemetri saat<br>_boot_||
|T-MQTT-06|Sesi telemetri kontinu_≥_30 menit<br>tanpa putus tak terjelaskan|rekaman sesi I2||
|T-OTA-01|Pembaruan normal: IDLE sampai<br>CONFIRMED|hasil/ota_<br>status_T-OTA-01.<br>log||
|T-OTA-02|Hash salah: berhenti di FAILED, slot<br>aktif utuh|...T-OTA-02.log||
|T-OTA-03|Unduhan terputus: FAILED karena<br>tenggat, fungsi tetap|...T-OTA-03.log||
|T-OTA-04|Uji mandiri gagal: SELF_TEST_→_<br>ROLLED_BACK|...T-OTA-04.log||
|T-OTA-05|Gagal_boot_: pengawas waktu<br>memulihkan slot lama|...T-OTA-05.log||
|T-OTA-06|Penurunan versi ditolak di OFFERED|...T-OTA-06.log||
|T-OTA-07|Potongan ganda dan tidak berurutan:<br>hash akhir tetap cocok|...T-OTA-07.log||
|T-RPL-01|Modereplayberjalan penuh atas<br>cuplikan berlabel|hasil/replay_<br>hasil.csv||
|T-LIV-01|Modelivemembaca sensor; garis|hasil/live_||
||dasar dan hanyutan terekam|rekaman.csv||



## **C.2 Pengujian Kelas 5C** 

**Tabel C.2.** Matriks pengujian Kelas 5C 

|**Kode**|**Yang diuji**|**Bukti**|**Status**|
|---|---|---|---|
|T-ING-01|Muatan bukan JSON ditolak dengan|hasil/surat_||
||alasanjson_tidak_sah|mati_contoh.csv||
|T-ING-02|Versi skema tidak dikenal ditolak dan|hasil/surat_||
||tercatat|mati_contoh.csv||



_bersambung_ 

Teknologi IoT 5A & 5C 

60 

C.2. PENGUJIAN KELAS 5C 

_Tabel C.2 (lanjutan)_ 

|**Kode**|**Yang diuji**|**Bukti**|**Status**|
|---|---|---|---|
|T-ING-03|Medan wajib hilang ditolak dengan<br>nama medannya|hasil/surat_<br>mati_contoh.csv||
|T-ING-04|device_idmuatan berbeda dari<br>topik ditolak|hasil/surat_<br>mati_contoh.csv||
|T-ING-05|Muatan melampaui ukuran maksimum<br>ditolak tanpa diproses sebagian|hasil/surat_<br>mati_contoh.csv||
|T-MQTT-04|Deduplikasi QoS 1: baris tersimpan<br>sama dengan pesan unik terbit, pada<br>sesi yang sengaja diputus|hasil/bukti_<br>dedup.log||
|T-DB-01|Batasan keunikan ada di basis data,<br>bukan hanya di kode|basisdata/skema.<br>sql||
|T-DB-02|Medanmodedansynthetic<br>tersimpan dan dipakai menyaring|kueri laporan +<br>stat.json||
|T-DB-03|Kueri agregasi berjendela waktu<br>berjalan atas volume data uji|query/*.sql+<br>waktu eksekusi||
|T-DSH-01|Tiga keadaan perangkat terbedakan:<br>daring, luring terberitahu, hilang<br>kontak|tangkapan dasbor +<br>rekaman||
|T-DSH-02|Versi firmware di dasbor berasal dari<br>telemetri, bukan catatan unggahan|tangkapan dasbor||
|T-DSH-03|Kemajuan kampanye OTA per<br>perangkat tampil, perangkat mandek<br>terdeteksi|tangkapan dasbor +<br>rekaman||
|T-OTS-01|Manifes yang dibangkitkan lolos<br>pemeriksaan perangkat|hasil/registri_<br>firmware.csv||
|T-OTS-02|Pemotongan biner: jumlah potongan<br>dan hash total konsisten|keluaran pemotong||
|T-OTS-03|Riwayat kampanye gagal tercatat,<br>bukan hanya yang berhasil|hasil/registri_<br>firmware.csv||
|T-STA-01|Keenam kelompok statistik terisi dari<br>data nyata|hasil/stat.json||
|T-STA-02|Angka pada PDF cocok dengan<br>hitungan manual atas berkas.dat|perbandingan tertulis||
|T-STA-03|Uji hipotesis melaporkan asumsi,<br>ukuran efek, dan selang|dok/laporan.pdf||
|T-REP-01|Rantai laporan berjalan dengan satu<br>perintah|laporan_<br>otomatis/<br>jalankan.sh||
|T-REP-02|Dua kali menjalankan atas periode<br>sama menghasilkan statistik sama|duastat.json+ hash||
|T-REP-03|Halaman metadata memuat periode,<br>versi, jumlah baris, dan hash|hasil/laporan_*.<br>pdf||



_bersambung_ 

Teknologi IoT 5A & 5C 

61 

LAMPIRAN C. MATRIKS PENGUJIAN 

_Tabel C.2 (lanjutan)_ 

|**Kode**|**Yang diuji**|**Bukti**|**Status**|
|---|---|---|---|
|T-SEC-01|Muatan berisi karakter khusus L<sup>A</sup>TEX<br>tidak merusak pembangkitan PDF|log pembangkitan + PDF<br>hasil||
|T-SEC-02|Muatan berisi pola perintah_shell_tidak<br>dieksekusi|log pembangkitan||
|T-SEC-03|pdflatexdijalankan tanpa_shell_<br>_escape_|jalankan.sh||
|T-SEC-04|Arsip dan riwayat_commit_bebas<br>kredensial|keluaran pemindaian||



## **C.3 Pengujian integrasi bersama** 

**Tabel C.3.** Matriks pengujian integrasi 

|**Kode**|**Yang diuji**|**Bukti**|**Status**|
|---|---|---|---|
|I1|Kontrak diperiksa silang; satu muatan contoh<br>diterbitkan dan diurai di hadapan kedua<br>kelompok|berita acara I1||
|I2|Telemetri_≥_30 menit; selisih jumlah pesan<br>terbit dan baris tersimpan dijelaskan dengan<br>angka|berita acara I2||
|I3|Kampanye OTA berhasil; dasbor<br>menunjukkan versi baru; telemetri berlanjut|berita acara I3||
|I4|Kampanye OTA gagal; ROLLED_BACK;<br>dasbor melaporkan kegagalan|berita acara I4||
|I5|Laporan PDF atas periode I2–I4; angka<br>cocok; data sintetis tersaring|berita acara I5 + PDF||
|I6|Ketahanan: jaringan diputus, broker<br>dimatikan, papan dimatikan paksa; lama<br>pemulihan dan data hilang tercatat|berita acara I6||



Teknologi IoT 5A & 5C 

62 

## **LAMPIRAN D** 

# **Templat Laporan dan gnuplot** 

#### **Berkas templat disertakan terpisah** 

Seluruh templat yang dikutip di lampiran ini tersedia sebagai berkas di dalam arsip sumber dokumen ini, pada direktori template/. Yang dikutip di sini adalah bagian pentingnya; berkas lengkapnya ada di arsip. 

#### **Templat gnuplot belum dirender** 

Berkas .gp pada lampiran ini **belum pernah dijalankan** , karena gnuplot tidak terpasang pada lingkungan tempat dokumen ini disusun dan tidak dapat dipasang di sana. Berkas disusun mengikuti dokumentasi resmi [16], tetapi keluaran visualnya belum diverifikasi. Status: **[PERLU VERIFIKASI]** . Templat L<sup>A</sup> TEX pada lampiran ini, sebaliknya, disusun dengan paket yang sama dengan dokumen ini dan dapat dikompilasi. 

## **D.1 Templat laporan mahasiswa** 

Berkas: template/laporan_mahasiswa/laporan.tex 

**Listing D.1.** Kerangka preambel dan struktur laporan mahasiswa 

1 <mark>\</mark> **<mark>documentclass</mark>** <mark>[11pt,a4paper]{article}</mark> 2 <mark>\</mark> **<mark>usepackage</mark>** <mark>[T1]{fontenc}\</mark> **<mark>usepackage</mark>** <mark>[utf8]{inputenc}</mark> 3 <mark>\</mark> **<mark>usepackage</mark>** <mark>{mathptmx}\</mark> **<mark>usepackage</mark>** <mark>[scaled=0.90]{helvet}\</mark> **<mark>usepackage</mark>** <mark>{courier}</mark> 4 <mark>\</mark> **<mark>usepackage</mark>** <mark>[a4paper,margin=2.5cm]{geometry}</mark> 5 <mark>\</mark> **<mark>usepackage</mark>** <mark>{amsmath,graphicx,booktabs,tabularx,longtable}</mark> 6 <mark>\</mark> **<mark>usepackage</mark>** <mark>[table]{xcolor}\</mark> **<mark>usepackage</mark>** <mark>{caption}\</mark> **<mark>usepackage</mark>** <mark>{enumitem}</mark> 7 <mark>\</mark> **<mark>usepackage</mark>** <mark>{listings}\</mark> **<mark>usepackage</mark>** <mark>[numbers,sort&compress]{natbib}</mark> 8 <mark>\</mark> **<mark>usepackage</mark>** <mark>[hidelinks]{hyperref}\</mark> **<mark>usepackage</mark>** <mark>{url}</mark> 9 10 _<mark>% Angka hasil TIDAK diketik di berkas ini. Seluruhnya dari nilai.tex.</mark>_ 11 <mark>\</mark> **<mark>input</mark>** <mark>{nilai}</mark> 12 13 <mark>\</mark> **<mark>title</mark>** <mark>{Laporan Penugasan Teknologi IoT\\</mark> 14 <mark>\</mark> **<mark>large</mark>** <mark>Kelas [ISI KELAS] -- Kelompok [ISI NOMOR]}</mark> 15 <mark>\</mark> **<mark>author</mark>** <mark>{[ISI NAMA ANGGOTA]}</mark> 16 <mark>\</mark> **<mark>date</mark>** <mark>{[ISI TANGGAL]}</mark> 17 18 <mark>\</mark> **<mark>begin</mark>** <mark>{document}</mark> 19 <mark>\maketitle</mark> 20 21 <mark>\</mark> **<mark>section</mark>** <mark>{Ringkasan}</mark> 22 _<mark>% Apa yang dikerjakan, apa yang berhasil, apa yang belum.</mark>_ 23 24 <mark>\</mark> **<mark>section</mark>** <mark>{Data dan Pembagiannya}</mark> 25 _<mark>% Kartu data ringkas; protokol pembagian; manifes uji dan hash-nya.</mark>_ 26 27 <mark>\</mark> **<mark>section</mark>** <mark>{Metode}</mark> 28 _<mark>% Pra-pemrosesan, model, hiperparameter, seed, versi pustaka.</mark>_ 29 30 <mark>\</mark> **<mark>section</mark>** <mark>{Hasil}</mark> 31 _<mark>% Tabel metrik dengan sebaran; gambar dari gnuplot.</mark>_ 32 33 <mark>\</mark> **<mark>section</mark>** <mark>{Pengujian dan Bukti}</mark> 34 _<mark>% Rujuk matriks pengujian; sebut nama berkas bukti setiap angka.</mark>_ 35 36 <mark>\</mark> **<mark>section</mark>** <mark>{Keterbatasan dan Butir Belum Selesai}</mark> 37 _<mark>% Wajib ada. Termasuk daftar [PERLU VERIFIKASI].</mark>_ 38 

63 

LAMPIRAN D. TEMPLAT LAPORAN DAN GNUPLOT 

39 <mark>\</mark> **<mark>section</mark>** <mark>{Pernyataan Integritas}</mark> 40 _<mark>% Lima butir sesuai Bagian Keamanan dan Integritas Teknis.</mark>_ 41 42 <mark>\</mark> **<mark>bibliographystyle</mark>** <mark>{IEEEtran}</mark> 43 <mark>\</mark> **<mark>bibliography</mark>** <mark>{referensi}</mark> 44 <mark>\</mark> **<mark>end</mark>** <mark>{document}</mark> 

### **D.1.1 Cara menyisipkan gambar gnuplot** 

**Listing D.2.** Penyisipan gambar gnuplot dengan keterangan yang menyebut berkas sumbernya 

1 <mark>\</mark> **<mark>begin</mark>** <mark>{figure}[htbp]</mark> 2 <mark>\</mark> **<mark>centering</mark>** 3 <mark>\includegraphics[width=0.78\</mark> **<mark>textwidth</mark>** <mark>]{gbr/skor_per_lipatan.pdf}</mark> 4 <mark>\</mark> **<mark>caption</mark>** <mark>[Macro-F1 per lipatan validasi silang]{Macro-F1 per lipatan validasi</mark> 5 <mark>silang. Sumber data: \</mark> **<mark>texttt</mark>** <mark>{dat/skor\_per\_lipatan.dat}; skrip:</mark> 6 <mark>\</mark> **<mark>texttt</mark>** <mark>{gnuplot/skor\_per\_lipatan.gp}. Garis putus-putus adalah garis</mark> 7 <mark>dasar regresi logistik.}</mark> 8 <mark>\</mark> **<mark>label</mark>** <mark>{gbr:skorlipatan}</mark> 9 <mark>\</mark> **<mark>end</mark>** <mark>{figure}</mark> 

#### **Setiap keterangan gambar menyebut berkas sumbernya** 

Pola pada Listing D.2 adalah pola yang wajib dipakai: keterangan gambar menyebut berkas .dat dan berkas .gp-nya. Dengan begitu penilai dapat memeriksa gambar mana pun tanpa bertanya. 

## **D.2 Templat gnuplot** 

### **D.2.1 Berkas pengaturan bersama** 

Berkas: template/gnuplot/umum.gp, dimuat setiap skrip gambar dengan load "umum.gp". 

**Listing D.3.** Pengaturan bersama seluruh gambar 

1 _<mark># umum.gp -- pengaturan bersama. Dimuat oleh setiap skrip gambar.</mark>_ 2 _<mark># BELUM DIVERIFIKASI SECARA VISUAL: jalankan dan sesuaikan bila perlu.</mark>_ 3 4 **<mark>set terminal</mark>** <mark>pdfcairo enhanced font "Helvetica,10" size 12cm,8cm</mark> 5 **<mark>set</mark>** <mark>encoding utf8</mark> 6 **<mark>set datafile</mark>** <mark>separator whitespace</mark> 7 **<mark>set datafile</mark>** <mark>missing "NA"</mark> 8 9 **<mark>set</mark>** <mark>border 3 lw 1 lc rgb "#6E6E6E"</mark> _<mark># hanya sumbu bawah dan kiri</mark>_ 10 **<mark>set</mark>** <mark>xtics nomirror</mark> 11 **<mark>set</mark>** <mark>ytics nomirror</mark> 12 **<mark>set</mark>** <mark>grid ytics lc rgb "#D6DBE1" lw 1 lt 1</mark> 13 **<mark>set key</mark>** <mark>top left reverse Left samplen 2 spacing 1.2</mark> 14 15 _<mark># Deret dibedakan oleh warna DAN jenis garis/penanda, agar terbaca pada</mark>_ 16 _<mark># cetakan hitam putih.</mark>_ 17 **<mark>set style</mark>** <mark>line 1 lc rgb "#265C91" lw 2 pt 7 ps 0.7 dt 1</mark> 18 **<mark>set style</mark>** <mark>line 2 lc rgb "#964B00" lw 2 pt 5 ps 0.7 dt 2</mark> 19 **<mark>set style</mark>** <mark>line 3 lc rgb "#185636" lw 2 pt 9 ps 0.8 dt 4</mark> 20 **<mark>set style</mark>** <mark>line 4 lc rgb "#462D6E" lw 2 pt 11 ps 0.8 dt 5</mark> 21 **<mark>set style</mark>** <mark>line 9 lc rgb "#842020" lw 1.5 dt 3</mark> _<mark># garis dasar / ambang</mark>_ 

### **D.2.2 Gambar 1 — metrik per lipatan** 

**Listing D.4.** skor_per_lipatan.gp 

1 _<mark># Masukan: dat/skor_per_lipatan.dat</mark>_ 2 _<mark># Kolom: 1 lipatan 2 macro_f1 3 balanced_acc 4 f1_garis_dasar</mark>_ 

Teknologi IoT 5A & 5C 

64 

D.2. TEMPLAT GNUPLOT 

3 <mark>load "umum.gp"</mark> 4 **<mark>set output</mark>** <mark>"gbr/skor_per_lipatan.pdf"</mark> 5 6 **<mark>set xlabel</mark>** <mark>"Lipatan validasi silang"</mark> 7 **<mark>set ylabel</mark>** <mark>"Skor (0-1)"</mark> 8 **<mark>set yrange</mark>** <mark>[0:1]</mark> 9 **<mark>set</mark>** <mark>xtics 1</mark> 10 **<mark>set style</mark>** <mark>data linespoints</mark> 11 12 **<mark>plot</mark>** <mark>"dat/skor_per_lipatan.dat"</mark> **<mark>using</mark>** <mark>1:2 ls 1</mark> **<mark>title</mark>** <mark>"Macro-F1", \</mark> 13 <mark>""</mark> **<mark>using</mark>** <mark>1:3 ls 2</mark> **<mark>title</mark>** <mark>"Balanced accuracy", \</mark> 14 <mark>""</mark> **<mark>using</mark>** <mark>1:4 ls 9</mark> **<mark>with</mark>** <mark>lines</mark> **<mark>title</mark>** <mark>"Garis dasar"</mark> 

### **D.2.3 Gambar 2 — distribusi kumulatif kelatenan** 

### **Listing D.5.** latensi_cdf.gp 

1 _<mark># Masukan: dat/latensi.dat -- satu kolom: latensi ujung ke ujung (ms)</mark>_ 2 <mark>load "umum.gp"</mark> 3 **<mark>set output</mark>** <mark>"gbr/latensi_cdf.pdf"</mark> 4 5 **<mark>stats</mark>** <mark>"dat/latensi.dat"</mark> **<mark>using</mark>** <mark>1 nooutput</mark> 6 <mark>n = STATS_records</mark> 7 <mark>p95 = STATS_up_quartile</mark> _<mark># ganti dengan p95 yang dihitung di tahap statistik</mark>_ 8 9 **<mark>set xlabel</mark>** <mark>"Kelatenan ujung ke ujung (ms)"</mark> 10 **<mark>set ylabel</mark>** <mark>"Proporsi kumulatif"</mark> 11 **<mark>set yrange</mark>** <mark>[0:1]</mark> 12 **<mark>set key</mark>** <mark>bottom right</mark> 13 14 _<mark># Sumbu x dipotong untuk keterbacaan; pemotongan WAJIB disebut di caption.</mark>_ 15 **<mark>set xrange</mark>** <mark>[0:*]</mark> 16 17 **<mark>plot</mark>** <mark>"dat/latensi_cdf.dat"</mark> **<mark>using</mark>** <mark>1:2 ls 1</mark> **<mark>with</mark>** <mark>lines</mark> **<mark>title</mark>** <mark>"CDF empiris", \</mark> 18 <mark>p95 ls 9</mark> **<mark>with</mark>** <mark>lines</mark> **<mark>title</mark>** <mark>"p95"</mark> 

#### **Mengapa CDF dihitung di tahap statistik, bukan di gnuplot** 

Pada Listing D.5, gnuplot membaca latensi_cdf.dat yang sudah berisi pasangan nilai dan proporsi kumulatif. Perhitungan CDF dilakukan di tahap statistik, bukan di dalam skrip gambar. Alasannya: angka yang muncul di laporan harus berasal dari stat.json agar dapat ditelusuri, dan perhitungan di dalam skrip gambar tidak meninggalkan jejak yang dapat diperiksa. 

### **D.2.4 Gambar 3 — diagram waktu kampanye OTA** 

**Listing D.6.** ota_timeline.gp 

1 _<mark># Masukan: dat/ota_timeline.dat</mark>_ 2 _<mark># Kolom: 1 indeks_perangkat 2 t_mulai_s 3 t_selesai_s 4 kode_keadaan</mark>_ 3 _<mark># kode_keadaan: 1 DOWNLOADING 2 VERIFYING 3 SELF_TEST</mark>_ 4 _<mark># 4 CONFIRMED 5 FAILED 6 ROLLED_BACK</mark>_ 5 <mark>load "umum.gp"</mark> 6 **<mark>set output</mark>** <mark>"gbr/ota_timeline.pdf"</mark> 7 8 **<mark>set xlabel</mark>** <mark>"Waktu sejak kampanye dimulai (s)"</mark> 9 **<mark>set ylabel</mark>** <mark>"Perangkat"</mark> 10 **<mark>set yrange</mark>** <mark>[-0.5:*]</mark> 11 **<mark>set</mark>** <mark>ytics 1</mark> 12 **<mark>unset</mark>** <mark>grid</mark> 13 **<mark>set style</mark>** <mark>fill solid 0.85 border lc rgb "#6E6E6E"</mark> 14 15 _<mark># Satu batang per interval keadaan; warna dari kode keadaan.</mark>_ 16 **<mark>plot</mark>** <mark>"dat/ota_timeline.dat"</mark> **<mark>using</mark>** <mark>\</mark> 17 <mark>(($2+$3)/2):1:(($3-$2)/2):(0.35):4 \</mark> 18 **<mark>with</mark>** <mark>boxxyerror lc variable notitle</mark> 

Teknologi IoT 5A & 5C 

65 

LAMPIRAN D. TEMPLAT LAPORAN DAN GNUPLOT 

## **D.3 Templat laporan otomatis Kelas 5C** 

Berkas: template/laporan_otomatis/laporan.tex dan nilai_contoh.tex 

**Listing D.7.** Bagian metadata laporan otomatis. Seluruh angka berasal dari nilai.tex. 

1 _<mark>% laporan.tex -- templat laporan otomatis.</mark>_ 2 _<mark>% Dapat dikompilasi sendiri dengan nilai_contoh.tex untuk memeriksa tata letak.</mark>_ 3 <mark>\IfFileExists{nilai.tex}{\</mark> **<mark>input</mark>** <mark>{nilai}}{\</mark> **<mark>input</mark>** <mark>{nilai_contoh}}</mark> 4 5 <mark>\</mark> **<mark>section</mark>** <mark>*{Metadata Laporan}</mark> 6 <mark>\</mark> **<mark>begin</mark>** <mark>{tabularx}{\</mark> **<mark>textwidth</mark>** <mark>}{@{}p{5.4cm}X@{}}</mark> 7 <mark>\toprule</mark> 8 <mark>Periode data & \periodeAwal{} sampai \periodeAkhir{} \\</mark> 9 <mark>Dibangkitkan pada & \waktuBangkit{} \\</mark> 10 <mark>Versi pembangkit & \versiPembangkit{} \\</mark> 11 <mark>Jumlah perangkat & \jumlahPerangkat{} \\</mark> 12 <mark>Baris masuk perhitungan & \barisDipakai{} \\</mark> 13 <mark>Baris dikecualikan & \barisDikecualikan{} (sintetis dan di luar rentang) \\</mark> 14 <mark>SHA-256 stat.json & \</mark> **<mark>texttt</mark>** <mark>{\hashStat{}} \\</mark> 15 <mark>\bottomrule</mark> 16 <mark>\</mark> **<mark>end</mark>** <mark>{tabularx}</mark> 17 18 <mark>\</mark> **<mark>section</mark>** <mark>*{Kesehatan Penerimaan}</mark> 19 <mark>Pada periode ini platform menerima \pesanDiterima{} pesan, menolak</mark> 20 <mark>\pesanDitolak{} pesan, dan membuang \pesanDuplikat{} duplikat; laju penolakan</mark> 21 <mark>\lajuPenolakan{}\</mark> _<mark>%. Rincian alasan penolakan ada pada</mark>_ 22 <mark>Tabel~\</mark> **<mark>ref</mark>** <mark>{tbl:alasantolak}.</mark> 

#### **Mekanisme \IfFileExists** 

Baris pertama pada Listing D.7 membuat templat dapat dikompilasi sendiri dengan nilai_ contoh.tex berisi nilai nol, untuk memeriksa tata letak tanpa menjalankan seluruh rantai. Saat rantai berjalan, nilai.tex hasil bangkitan ada dan dipakai. Tanpa mekanisme ini, kesalahan tata letak baru terlihat ketika pembangkitan berjalan, dan itu memperlambat penelusuran galat. 

## **D.4 Skrip penjalan rantai laporan** 

**Listing D.8.** jalankan.sh — satu perintah untuk seluruh rantai 

1 _<mark>#!/usr/bin/env bash</mark>_ 2 _<mark># Pemakaian: ./jalankan.sh <awal> <akhir></mark>_ 3 _<mark># Contoh : ./jalankan.sh 2027-01-15 2027-01-22</mark>_ 4 **<mark>set</mark>** <mark>-euo pipefail</mark> 5 6 <mark>AWAL="${1:?periode awal wajib diisi}"</mark> 7 <mark>AKHIR="${2:?periode akhir wajib diisi}"</mark> 8 <mark>KERJA="$(mktemp -d)"</mark> _<mark># direktori kerja tersendiri</mark>_ 9 **<mark>trap</mark>** <mark>’rm -rf "$KERJA"’ EXIT</mark> 10 11 <mark>mkdir -p dat gbr hasil</mark> 12 13 <mark>python3 tools/agregasi.py --awal "$AWAL" --akhir "$AKHIR" --keluar dat/</mark> 14 <mark>python3 tools/statistik.py --masukan dat/ --keluar hasil/stat.json</mark> 15 <mark>sha256sum hasil/stat.json > hasil/stat.json.sha256</mark> 16 17 **<mark>for</mark>** <mark>gp</mark> **<mark>in</mark>** <mark>gnuplot/*.gp;</mark> **<mark>do</mark>** 18 <mark>gnuplot "$gp"</mark> 19 **<mark>done</mark>** 20 21 <mark>python3 tools/bangkit_nilai.py --stat hasil/stat.json --keluar nilai.tex</mark> 22 23 _<mark># TANPA shell escape, dengan batas waktu.</mark>_ 24 **<mark>for</mark>** <mark>_</mark> **<mark>in</mark>** <mark>1 2;</mark> **<mark>do</mark>** 25 <mark>timeout 120 pdflatex -interaction=nonstopmode -no-shell-escape \</mark> 26 <mark>-output-directory "$KERJA" templat/laporan.tex</mark> 

Teknologi IoT 5A & 5C 

66 

D.4. SKRIP PENJALAN RANTAI LAPORAN 

27 **<mark>done</mark>** 

28 

- 29 <mark>cp "$KERJA/laporan.pdf" "hasil/laporan_$(date -u +%Y%m%d).pdf"</mark> 

- 30 <mark>sha256sum hasil/laporan_*.pdf >> hasil/laporan.sha256</mark> 31 **<mark>echo</mark>** <mark>"Selesai. Berkas perantara di dat/ dan hasil/ disimpan, tidak dibuang."</mark> 

#### **Tiga pengaman pada skrip di atas** 

-no-shell-escape mencegah sumber L<sup>A</sup> TEX menjalankan perintah; timeout mencegah kompilasi menggantung tak berbatas bila ada konstruksi yang memicu lingkar tak hingga; dan direktori kerja sementara memisahkan berkas antara kompilasi dari berkas yang disimpan. Ketiganya diuji pada T-SEC-01 sampai T-SEC-03. 

Teknologi IoT 5A & 5C 

67 

## **LAMPIRAN E** 

# **Pertanyaan Pertahanan Teknis** 

#### **Cara sesi pertahanan dijalankan** 

Setiap anggota kelompok menjawab pertanyaan tentang bagian yang menjadi tanggung jawabnya, dan sekurang-kurangnya satu pertanyaan tentang bagian anggota lain. Pertanyaan dijawab dengan merujuk berkas dan angka yang diserahkan, bukan dengan penjelasan umum. Jawaban “saya tidak mengerjakan bagian itu” sah untuk pertanyaan bagian lain, tetapi tidak sah untuk bagian sendiri. Daftar ini dibagikan di muka **dengan sengaja** : tujuannya bukan mengejutkan, tetapi memastikan hal-hal ini dipikirkan selama pengerjaan. 

## **E.1 Pertanyaan untuk Kelas 5A** 

### **E.1.1 Data dan pembagiannya** 

- **A1.** Tunjukkan hash berkas himpunan data Anda, lalu jelaskan apa yang berubah bila hash itu berbeda dari hash teman sekelompok Anda. 

- **A2.** Berapa baris atau seri waktu yang Anda baca, dan apakah angka itu sama dengan yang disebut laman UCI? Bila berbeda, apa penyebabnya? 

- **A3.** Apa variabel pengelompokan yang Anda pakai untuk pembagian data, dan mengapa justru itu, bukan yang lain? 

- **A4.** Tunjukkan di riwayat _commit_ bahwa manifes himpunan uji dibekukan sebelum penyetelan pertama. Bila tidak dapat ditunjukkan, apa akibatnya bagi angka yang Anda laporkan? 

- **A5.** Pada himpunan data Anda, sebutkan satu cara kebocoran data yang _nyaris_ terjadi, dan apa yang mencegahnya. 

- **A6.** Di baris kode mana parameter penskalaan dihitung? Tunjukkan bahwa perhitungan itu berada di dalam lipatan latih. 

- **A7.** _(khusus D1)_ Kelas air hanya memiliki 8 sampel. Apa yang Anda lakukan terhadap kenyataan itu, dan apa yang Anda tolak lakukan? 

- **A8.** _(khusus D2)_ Model Anda dilatih pada _batch_ mana dan diuji pada _batch_ mana? Pertanyaan apa yang dijawab susunan itu, dan pertanyaan apa yang _tidak_ dijawabnya? 

- **A9.** _(khusus D3)_ Berapa lebar jeda antara blok latih dan blok uji, dan berapa jendela yang Anda buang karenanya? Apa yang terjadi bila jeda itu dihilangkan? 

### **E.1.2 Pemodelan** 

- **A10.** Berapa skor garis dasar Anda, dan berapa selisihnya dengan model utama? Apakah sebaran kedua skor bertumpang tindih? 

- **A11.** Mengapa Macro-F1, bukan akurasi, yang menjadi metrik utama pada tugas Anda? 

- **A12.** Tunjukkan satu kelas atau satu rentang nilai yang paling sering salah diprediksi model Anda, dan ajukan satu dugaan penyebabnya. 

- **A13.** Bila Anda menjalankan ulang pelatihan dengan _seed_ yang sama, apakah hasilnya identik? Bila tidak, dari mana ketidakpastiannya? 

68 

E.2. PERTANYAAN UNTUK KELAS 5C 

### **E.1.3 Inferensi di papan** 

- **A14.** Berapa anggaran memori bobot yang Anda tetapkan, kapan Anda menetapkannya, dan dari mana angkanya? 

- **A15.** Berapa selisih maksimum keluaran papan terhadap Python atas 100 vektor acuan? Apakah selisih sebesar itu dapat dijelaskan oleh kuantisasi semata? 

- **A16.** Bila selisihnya lebih besar dari perkiraan kuantisasi, di mana Anda mencari penyebabnya terlebih dahulu, dan mengapa di sana? 

- **A17.** Berapa p95 waktu inferensi Anda, dan apakah pengukuran dilakukan dengan _cache_ dingin atau panas? 

- **A18.** Tunjukkan bahwa model.rs dibangkitkan skrip, bukan disalin tangan. Apa yang terjadi bila skrip itu dijalankan ulang sekarang? 

### **E.1.4 Firmware, MQTT, dan OTA** 

- **A19.** Jalur Rust mana yang Anda pilih, dan apa konsekuensi pilihan itu terhadap cara Anda menangani OTA? 

- **A20.** Apa yang terjadi pada perangkat Anda bila broker tiba-tiba hilang selama 10 menit? Tunjukkan di kode tempat perilaku itu ditentukan. 

- **A21.** Mengapa penulisan potongan OTA harus idempoten, dan di baris mana idempotensi itu dijamin? **A22.** Ceritakan apa yang terjadi, keadaan demi keadaan, ketika firmware baru gagal uji mandiri. Pada keadaan mana perangkat masih dapat diselamatkan tanpa kabel, dan pada keadaan mana tidak lagi? 

- **A23.** Mengapa uji mandiri harus memeriksa inferensi, bukan hanya memeriksa bahwa firmware berjalan? 

- **A24.** Bila pengawas waktu Anda ternyata tidak bekerja pada percobaan pertama T-OTA-05, bagaimana Anda memulihkan papan? 

## **E.2 Pertanyaan untuk Kelas 5C** 

### **E.2.1 Penerimaan dan penyimpanan** 

- **C1.** Tunjukkan satu baris di tabel surat mati, lalu jelaskan apa yang salah pada muatan itu dan bagaimana Anda mengetahuinya. 

- **C2.** Buktikan deduplikasi Anda bekerja. Berapa pesan unik yang diterbitkan 5A, dan berapa baris yang tersimpan? Bila berbeda, jelaskan selisihnya. 

- **C3.** Di mana batasan keunikan Anda berada: di kode atau di basis data? Apa bedanya ketika dua proses penerimaan berjalan bersamaan? 

- **C4.** Perangkat mengirim muatan dengan ts_sync bernilai false. Waktu mana yang Anda pakai untuk baris itu, dan apa akibatnya bagi perhitungan kelatenan? 

- **C5.** Tunjukkan indeks pada tabel telemetri Anda dan jelaskan kueri mana yang memerlukannya. 

- **C6.** Bagaimana Anda memastikan data sintetis tidak masuk statistik laporan akhir? Tunjukkan baris penyaringnya di kueri. 

### **E.2.2 Dasbor dan OTA** 

- **C7.** Bagaimana dasbor Anda membedakan perangkat yang dimatikan terkendali dari perangkat yang kehilangan daya? Mengapa pembedaan itu penting untuk OTA? 

- **C8.** Versi firmware yang ditampilkan dasbor berasal dari mana: telemetri atau catatan unggahan? Mengapa pilihan itu penting? 

Teknologi IoT 5A & 5C 

69 

LAMPIRAN E. PERTANYAAN PERTAHANAN TEKNIS 

- **C9.** Perangkat berhenti di DOWNLOADING dan tidak bergerak selama 15 menit. Bagaimana dasbor Anda mendeteksinya, dan apa yang ditampilkannya? 

- **C10.** Pada kampanye yang gagal, apa yang tercatat di registri Anda? Tunjukkan satu catatan kampanye gagal. 

- **C11.** Apa yang mencegah perangkat menerbitkan ke ota/offer? Tunjukkan konfigurasinya. 

### **E.2.3 Statistik dan laporan** 

- **C12.** Ambil satu angka di PDF laporan Anda. Tunjukkan berkas .dat, kueri, dan baris di stat.json yang menghasilkannya. 

- **C13.** Uji statistik mana yang Anda pakai, apa asumsinya, dan apakah asumsi itu terpenuhi oleh deret waktu Anda? Bila tidak, apa yang Anda tulis tentang keterbatasannya? 

- **C14.** Berapa ukuran efek yang Anda temukan, dan apakah besarnya berarti dalam praktik? Bedanya dengan nilai _p_ apa? 

- **C15.** Jalankan ulang rantai laporan atas periode yang sama sekarang. Apakah stat.json identik? Bila hash PDF berbeda, mengapa? 

- **C16.** Sebuah perangkat mengirim nama dengan karakter & dan \. Apa yang terjadi pada pembangkitan PDF Anda? Tunjukkan tempat nilai itu dibersihkan. 

- **C17.** Mengapa pdflatex dijalankan tanpa _shell escape_ , padahal _shell escape_ akan mempermudah beberapa hal? 

- **C18.** Mengapa CDF dihitung di tahap statistik, bukan di dalam skrip gnuplot? 

## **E.3 Pertanyaan bersama** 

- **B1.** Sebutkan satu hal di kontrak MQTT yang ditafsirkan berbeda oleh kedua kelas, dan bagaimana perbedaan itu ditemukan. 

- **B2.** Pada uji I2, berapa selisih jumlah pesan terbit dan baris tersimpan? Jelaskan selisihnya dengan angka, bukan dengan dugaan. 

- **B3.** Bila kontrak harus diubah sekarang, apa langkah-langkahnya, dan apa yang terjadi pada perangkat yang masih memakai versi lama? 

- **B4.** Apa satu hal pada sistem ini yang Anda ketahui belum benar, dan bagaimana Anda mengetahuinya? 

- **B5.** Angka mana pada laporan Anda yang paling Anda tidak yakini, dan apa yang diperlukan untuk meyakinkannya? 

- **B6.** Bila sistem ini dipasang di laboratorium selama satu bulan tanpa pengawasan, apa yang paling mungkin rusak lebih dulu, dan mengapa? 

- **B7.** Sebutkan satu pernyataan di laporan Anda yang bertanda **[PERLU VERIFIKASI]** , dan jelaskan apa yang menghalangi verifikasinya. 

#### **Catatan tentang pertanyaan B4 dan B5** 

Kedua pertanyaan itu bukan jebakan. Setiap sistem nyata memiliki bagian yang belum benar dan angka yang kurang diyakini pembuatnya. Kelompok yang dapat menunjuk keduanya dengan tepat menunjukkan pemahaman yang lebih dalam daripada kelompok yang menjawab bahwa semuanya sudah benar. 

Teknologi IoT 5A & 5C 

70 

## **LAMPIRAN F** 

# **Daftar Periksa Penyerahan** 

#### **Cara memakai daftar ini** 

Jalankan daftar ini sebelum menyerahkan arsip pada setiap milestone, bukan hanya pada M8. Butir yang belum terpenuhi dicatat di README sebagai butir terbuka, bukan dibiarkan tanpa keterangan. 

## **F.1 Daftar periksa bersama** 

**Tabel F.1.** Daftar periksa yang berlaku untuk kedua kelas 

#### **Butir** 

|□|Nama arsip mengikuti polaIoT5_{KELAS}_{NO}_M{n}.zip.|
|---|---|
|□|Struktur direktori sesuai Bagian 15.|
|□|README.mdmemuat ketujuh butir wajib.|
|□|Laporan berupa PDF**beserta**seluruh sumber.tex,.bib,.gp, dan.dat.|
|□|**Tidak ada**berkas.doc,.docx, atau PDF hasil ekspor Word di dalam arsip.|
|□|Laporan dapat dikompilasi dari nol dengan perintah yang tercantum diREADME, pada direktori bersih.|
|□|Setiap gambar pada laporan memiliki pasangan berkas.gpdan.dat, dan keterangannya menyebut keduanya.|
|□|Tidak ada tangkapan layar yang disajikan sebagai grafik hasil.|
|□|Setiap angka kinerja di laporan menyebut berkas sumbernya.|
|□|Setiap angka contoh diberi label_ilustratif_ atau_sintetis_.|
|□|Tidak ada pernyataan bahwa suatu pekerjaan telah dilakukan padahal belum.|
|□|Daftar butir yang belum selesai ada diREADMEdan di bagian keterbatasan laporan.|
|□|Setiap pernyataan bertanda**[PERLU VERIFIKASI]**disertai alasannya.|
|□|Bibliografi memuat atribusi himpunan data: nama resmi, donatur, DOI, lisensi CC BY 4.0, dan tanggal unduh.|
|□|Artikel asal himpunan data disitasi.|
|□|Dokumen kontrak MQTT dan OTA ada dikontrak/dengan nomor versi dan riwayat perubahan.|
|□|Berita acara setiap sesi integrasi ada dan ditandatangani.|
|□|Matriks pengujian Lampiran C terisi, dengan nama berkas bukti, bukan tanda centang.|
|□|Baris berstatusGAGALtetap disertakan beserta buktinya.|
|□|Halaman pernyataan integritas lima butir ada dan ditandatangani seluruh anggota.|
|□|Pembagian kerja yang_sebenarnya_dicantumkan.|



## **F.2 Daftar periksa keamanan** 

- **F.3 Daftar periksa khusus Kelas 5A** 

- **F.4 Daftar periksa khusus Kelas 5C** 

## **F.5 Pemeriksaan akhir kompilasi laporan** 

Kompilasi laporan dianggap bersih bila ketiga perintah berikut mengembalikan nol: 

**Listing F.1.** Pemeriksaan kompilasi bersih 

- 1 <mark>grep -c "^!" laporan.log</mark> _<mark># 0 error</mark>_ 

71 

LAMPIRAN F. DAFTAR PERIKSA PENYERAHAN 

### **Tabel F.2.** Daftar periksa keamanan, wajib dijalankan sebelum mengemas arsip 

||**Butir**|
|---|---|
|□|Pemindaian seluruh berkas arsip terhadap pola kata sandi, token, dan kunci: tidak ada temuan.|
|□|Pemindaian**riwayat commit**, bukan hanya berkas saat ini: tidak ada temuan.|
|□|Bila pernah ada rahasia ter-_commit_: rahasia sudah diganti, dan kejadiannya dicatat diREADME.|
|□|Berkaskonfigurasi.contoh.yamlatau.env.contohada, dengan nama kunci dan nilai kosong.|
|□|.gitignorememuat berkas rahasia dan sudah berlaku.|
|□|Tangkapan layar tidak memperlihatkan kredensial, alamat server internal, maupun token di bilah alamat.|
|□|Tidak ada kunci privat, sertifikat klien, maupun berkas.pemdi dalam arsip.|



**Tabel F.3.** Daftar periksa Kelas 5A 

||**Butir**|
|---|---|
|□|Kartu data lengkap untuk setiap himpunan data yang dipakai, dengan hash dan jumlah baris hasil hitungan sendiri.|
|□|Selisih terhadap metadata laman UCI dilaporkan, bila ada.|
|□|manifes_uji.jsonada beserta hash-nya, dan urutan_commit_membuktikan pembekuan sebelum penyetelan.|
|□|Protokol pembagian sesuai Gambar 6.1, dan pilihan satuan pembagian dibenarkan di laporan.|
|□|Parameter penskalaan dihitung di dalam lipatan latih; tempatnya dapat ditunjuk di kode.|
|□|Garis dasar dilatih dan dilaporkan sebagai pembanding.|
|□|Metrik dilaporkan per lipatan, bukan hanya rata-rata.|
|□|Matriks kerancuan penuh (klasifikasi) atau sebaran residu (regresi) disertakan.|
|□|model.rsdibangkitkan skrip; skripnya disertakan dan dapat dijalankan ulang.|
|□|Anggaran memori bobot dan penyangga kerja dinyatakan, beserta sumber angkanya dari lembar data papan.|
|□|Nomor revisi dan tanggal unduh lembar data papan dicatat.|
|□|_≥_100 vektor acuan diuji, termasuk kasus batas dan kelas paling jarang.|
|□|Ambang selisih keluaran dinyatakan_sebelum_pengujian.|
|□|Waktu inferensi dari_≥_1000 pengulangan: median, p95, maksimum, beserta keadaan_cache_.|
|□|Versi_crate_Rust dan ESP-IDF tercatat;Cargo.lockdisertakan.|
|□|partisi.csvdisertakan.|
|□|T-OTA-01 sampai T-OTA-07 dijalankan; log masing-masing disertakan.|
|□|Kedua skenario_rollback_(T-OTA-04 dan T-OTA-05) terbukti.|
|□|Modereplaydan modelivekeduanya dijalankan.|
|□|Batas klaim kedua mode dinyatakan: angkareplaytidak disajikan sebagai akurasi pengenalan gas nyata.|



Teknologi IoT 5A & 5C 

72 

F.5. PEMERIKSAAN AKHIR KOMPILASI LAPORAN 

### **Tabel F.4.** Daftar periksa Kelas 5C 

||**Butir**|
|---|---|
|□|Berkas skema validasi muatan ada, dan validasi memakainya, bukan pemeriksaan_ad hoc_di kode.|
|□|Tabel surat mati memuat muatan utuh, alasan, penanda waktu, topik asal, dan versi skema yang diharapkan.|
|□|Kelima kelas penolakan T-ING-01 sampai T-ING-05 terbukti dengan contoh baris.|
|□|Deduplikasi dibuktikan dengan sesi yang sengaja diputus (bukti_dedup.log).|
|□|Batasan keunikan ada di basis data, bukan hanya di kode.|
|□|skema.sqldan skrip migrasi disertakan; indeks dibenarkan.|
|□|Medanschema_version,mode, dansynthetictersimpan dan dipakai menyaring di kueri laporan.|
|□|Dasbor memenuhi keenam butir D1–D6.|
|□|Tiga keadaan perangkat terbedakan di dasbor.|
|□|Registri firmware memuat riwayat kampanye gagal, bukan hanya yang berhasil.|
|□|Perangkat tidak memiliki hak terbit keota/offerdanota/chunk; konfigurasinya dapat ditunjukkan.|
|□|Keenam kelompok statistik pada Tabel 12.1 terisi dari data nyata.|
|□|Setiap uji hipotesis melaporkan hipotesis, asumsi, ukuran efek, selang, dan jumlah pembandingan.|
|□|Tidak ada kata “signifikan” tanpa angka pendamping.|
|□|Rantai laporan berjalan dengan satu perintah; perintahnya tercantum diREADME.|
|□|Periode data adalah parameter perintah, bukan nilai tertanam.|
|□|Halaman metadata laporan memuat periode, waktu pembangkitan, versi pembangkit, jumlah baris, dan hash<br>stat.json.|
|□|Seluruh angka di PDF berasal darinilai.tex; tidak ada angka yang diketik langsung ke.tex.|
|□|Seluruh berkas perantara disimpan, tidak dibuang setelah PDF jadi.|
|□|pdflatexdijalankan tanpa_shell escape_, dengan batas waktu, di direktori kerja tersendiri.|
|□|T-SEC-01 dan T-SEC-02 diuji dengan muatan yang sengaja memuat karakter khusus dan pola perintah.|
|□|Hashstat.jsondan hash PDF laporan dicatat.|



2 <mark>grep -c "Citation.*undefined" laporan.log</mark> _<mark># 0 sitasi tak terdefinisi</mark>_ 3 <mark>grep -c "Reference.*undefined" laporan.log</mark> _<mark># 0 rujukan tak terdefinisi</mark>_ 

#### **Sitasi tak terdefinisi hampir selalu berarti bibtex belum dijalankan** 

Urutan kompilasi yang benar adalah pdflatex, lalu bibtex, lalu pdflatex dua kali lagi. Dua jalan terakhir diperlukan agar nomor sitasi, rujukan silang, daftar isi, dan daftar gambar konvergen. Bila gaya sitasi yang Anda pakai tidak tersedia pada distribusi TEX penilai, sertakan berkas .bst-nya di dalam arsip. 

Teknologi IoT 5A & 5C 

73 

# **Daftar Pustaka** 

- [1] A. Ziyatdinov, J. Fonollosa, L. Fernández, A. Gutierrez-Gálvez, S. Marco, and A. Perera, “Bioinspired early detection through gas flow modulation in chemo-sensory systems,” _Sensors and Actuators B: Chemical_ , vol. 206, pp. 538–547, 2015. 

- [2] A. Vergara, S. Vembu, T. Ayhan, M. A. Ryan, M. L. Homer, and R. Huerta, “Chemical gas sensor drift compensation using classifier ensembles,” _Sensors and Actuators B: Chemical_ , vol. 166-167, pp. 320–329, 2012. 

- [3] I. Rodriguez-Lujan, J. Fonollosa, A. Vergara, M. Homer, and R. Huerta, “On the calibration of sensor arrays for pattern recognition using the minimal number of experiments,” _Chemometrics and Intelligent Laboratory Systems_ , vol. 130, pp. 123–134, 2014. 

- [4] J. Fonollosa, S. Sheik, R. Huerta, and S. Marco, “Reservoir computing compensates slow response of chemosensor arrays exposed to fast varying gas concentrations in continuous monitoring,” _Sensors and Actuators B: Chemical_ , vol. 215, pp. 618–629, 2015. 

- [5] _esp-hal: Bare-metal Hardware Abstraction Layer for Espressif Devices_ , Espressif Systems, dokumentasi API; diakses 2026-12-04. [Online]. Available: https://docs.espressif.com/projects/ rust/esp-hal/latest/ 

- [6] _The Rust on ESP Book_ , Espressif Systems, esp-rs, diakses 2026-12-04. [Online]. Available: https://docs.esp-rs.org/book/ 

- [7] _ESP-IDF Programming Guide: Over The Air Updates (OTA) – ESP32-S3_ , Espressif Systems, versi stable; diakses 2026-12-04. [Online]. Available: https://docs.espressif.com/projects/esp-idf/en/ stable/esp32s3/api-reference/system/ota.html 

- [8] _ESP-IDF Programming Guide: Partition Tables – ESP32-S3_ , Espressif Systems, versi stable; diakses 2026-12-04. [Online]. Available: https://docs.espressif.com/projects/esp-idf/en/stable/ esp32s3/api-guides/partition-tables.html 

- [9] M. Kelly, R. Longjohn, and K. Nottingham, “The UCI machine learning repository,” Laman repositori, diakses 2026-12-04. [Online]. Available: https://archive.ics.uci.edu/ 

- [10] A. Ziyatdinov and J. Fonollosa, “Gas sensor array under flow modulation,” UCI Machine Learning Repository, 2014, donasi 2014-09-09; lisensi CC BY 4.0. [Online]. Available: https://archive.ics.uci.edu/dataset/308/gas+sensor+array+under+flow+modulation 

- [11] A. Vergara, “Gas sensor array drift dataset at different concentrations,” UCI Machine Learning Repository, 2013, donasi 2013-10-22; lisensi CC BY 4.0. [Online]. Available: https://archive.ics.uci.edu/dataset/270/gas+sensor+array+drift+dataset 

- [12] J. Fonollosa, “Gas sensor array under dynamic gas mixtures,” UCI Machine Learning Repository, 2015, donasi 2015-03-19; lisensi CC BY 4.0. [Online]. Available: https: //archive.ics.uci.edu/dataset/322/gas+sensor+array+under+dynamic+gas+mixtures 

- [13] _MQTT Version 5.0 – OASIS Standard_ , OASIS Open, 2019, diakses 2026-12-04. [Online]. Available: https://docs.oasis-open.org/mqtt/mqtt/v5.0/mqtt-v5.0.html 

- [14] _mosquitto.conf – Configuration File for Mosquitto MQTT Broker_ , Eclipse Mosquitto, halaman manual bagian 5; diakses 2026-12-04. [Online]. Available: https://mosquitto.org/man/ mosquitto-conf-5.html 

74 

DAFTAR PUSTAKA 

- [15] _ThingsBoard MQTT Device API Reference_ , ThingsBoard, diakses 2026-12-04. [Online]. Available: https://thingsboard.io/docs/reference/mqtt-api/ 

- [16] _gnuplot Documentation_ , gnuplot development team, diakses 2026-12-04. [Online]. Available: http://www.gnuplot.info/documentation.html 

Teknologi IoT 5A & 5C 

75 

