# skor_per_lipatan.gp -- Metrik per lipatan validasi silang bersarang arah maju (B3..B7).
# Masukan: dat/skor_per_lipatan.dat
# Kolom: 1 lipatan | 2 macro_f1_utama | 3 balanced_acc_utama | 4 f1_garis_dasar | 5 batch_uji
load "gnuplot/umum.gp"
set output "gbr/skor_per_lipatan.pdf"

set xlabel "Lipatan validasi silang luar (B3 sampai B7)"
set ylabel "Skor (0-1)"
set yrange [0.5:1.02]
set xrange [0.8:5.2]
set xtics ("1 (B3)" 1, "2 (B4)" 2, "3 (B5)" 3, "4 (B6)" 4, "5 (B7)" 5)
set key bottom right
set style data linespoints

plot "dat/skor_per_lipatan.dat" using 1:2 ls 1 title "Macro-F1 (LogReg utama)", \
     "" using 1:3 ls 2 title "Balanced accuracy (LogReg utama)"
