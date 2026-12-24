# skor_jarak_batch.gp -- Kinerja pada himpunan uji beku B8-B10 terhadap jarak bulan dari B7.
# Masukan: dat/skor_jarak_batch.dat
# Kolom: 1 jarak_batch | 2 jarak_bulan | 3 mlp_f1 | 4 logreg_f1 | 5 mlp_bal | 6 logreg_bal
load "gnuplot/umum.gp"
set output "gbr/skor_jarak_batch.pdf"

set xlabel "Jarak waktu dari batch latih terakhir B7 (bulan)"
set ylabel "Macro-F1 (0-1)"
set yrange [0.5:1.0]
set xrange [0:16.5]
set key top right
set style data linespoints

plot "dat/skor_jarak_batch.dat" using 2:4 ls 1 title "Regresi Logistik (model utama)", \
     "" using 2:3 ls 2 title "MLP 128-32-6 (pembanding)"
