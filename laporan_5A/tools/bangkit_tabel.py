"""Generate report tables and macros from pinned repository evidence. Python 3 stdlib."""
import json, csv, re, hashlib
from pathlib import Path
root = Path(__file__).resolve().parent.parent
h = root/'bukti/hasil'
out = root/'tabel'
out.mkdir(exist_ok=True)
def read(n): return json.loads((h/n).read_text(encoding='utf-8'))
def fmt(x,n=4): return f'{x:.{n}f}'.replace('.',',')
def num(x): return f'{x:,}'.replace(',','.')
def row(*v): return ' & '.join(map(str,v))+' '+chr(92)*2
def put(name,rows): (out/(name+'.tex')).write_text('% Generated from repository evidence; do not edit values manually.\n'+'\n'.join(rows)+'\n',encoding='utf-8')
data=read('ringkasan_inspeksi_data.json')['D2']
manifest=read('manifes_uji.json'); met=read('metrik_P2.json'); quant=read('kuantisasi_simulasi.json'); m4=read('ringkasan_m4.json'); i2=read('ringkasan_I2_30mnt.json')
assert hashlib.sha256((h/'manifes_uji.json').read_bytes()).hexdigest()==(h/'manifes_uji.json.sha256').read_text().split()[0]
assert sum(data['baris_per_batch'].values())==manifest['jumlah_baris_total']
months=['1--2','3, 4, 8--10','11--13','14--15','16','17--20','21','22--23','24, 30','36']
put('batch',[row('B'+str(i),months[i-1],num(data['baris_per_batch']['B'+str(i)]),'Pengembangan' if i<=7 else 'Holdout') for i in range(1,11)])
put('kelas',[row(k.split('(')[1][:-1],num(v),fmt(data['rentang_konsentrasi_ppmv'][k][0],1)+'--'+fmt(data['rentang_konsentrasi_ppmv'][k][1],1)) for k,v in data['distribusi_kelas'].items()])
cv=met['nested_cv_luar_B3_B7']
put('fold',[row('B'+str(r['batch_uji']),fmt(r['logreg_macro_f1']),fmt(r['logreg_balanced_acc']),fmt(r['mlp_macro_f1']),fmt(r['mlp_balanced_acc'])) for r in cv['per_lipatan']])
gab=met['uji_beku_B8_B10_gabungan']; lr=gab['logreg']; mlp=gab['mlp']
put('banding',[row('Rerata CV Macro-F1',fmt(cv['logreg_macro_f1_rerata']),fmt(cv['mlp_macro_f1_rerata'])),row('SD CV Macro-F1',fmt(cv['logreg_macro_f1_sd']),fmt(cv['mlp_macro_f1_sd'])),row('Rerata CV BalAcc',fmt(cv['logreg_balanced_acc_rerata']),fmt(cv['mlp_balanced_acc_rerata']))]+[row('Holdout '+title,fmt(lr[k]),fmt(mlp[k])) for k,title in [('macro_f1','Macro-F1'),('balanced_accuracy','BalAcc'),('accuracy','akurasi')]])
put('holdout',[row('B'+str(r['batch_uji']),fmt(r['jarak_bulan'],1),num(r['jumlah_sampel']),fmt(r['logreg']['macro_f1']),fmt(r['mlp']['macro_f1'])) for r in met['uji_beku_B8_B10_per_jarak']])
put('perkelas',[row(k.capitalize(),fmt(d['presisi']),fmt(d['recall']),fmt(d['f1']),num(d['dukungan'])) for k,d in lr['per_kelas'].items()])
names=['Etanol','Etilena','Amonia','Asetaldehida','Aseton','Toluena']
put('matriks',[row(n,*[r'\textbf{'+str(v)+'}' if j==i else str(v) for j,v in enumerate(lr['matriks_kerancuan'][i])]) for i,n in enumerate(names)])
dev=quant['seleksi_gerbang_G3_B1_B7']; test=quant['percobaan_gerbang_G3']
put('kuantisasi',[row('Dev '+k,num(dev['jumlah_sampel']),fmt(dev[key]['selisih_skor_maks'],8),dev[key]['beda_label']) for k,key in [('int8','int8'),('i16','i16_fixed_point')]]+[row('Holdout '+k,num(lr['jumlah_sampel']),fmt(test[key]['selisih_skor_maks'],8),test[key]['beda_label_dari_4364']) for k,key in [('int8','int8'),('i16','i16_fixed_point')]]+[row('Papan i16',m4['uji_vektor_acuan']['jumlah_vektor'],fmt(m4['uji_vektor_acuan']['selisih_skor_maks_papan_vs_py_f32'],7),m4['uji_vektor_acuan']['jumlah_beda_label_vs_py_f32'])])
mac={'JumlahData':num(manifest['jumlah_baris_total']),'JumlahLatih':num(manifest['jumlah_baris_latih']),'JumlahUji':num(manifest['jumlah_baris_uji']),'FcvLog':fmt(cv['logreg_macro_f1_rerata']),'FcvMlp':fmt(cv['mlp_macro_f1_rerata']),'FholdLog':fmt(lr['macro_f1']),'FholdMlp':fmt(mlp['macro_f1']),'BobotByte':num(quant['ukuran_bobot_byte']),'BufferByte':num(quant['penyangga_kerja_byte']),'BedaPapan':str(m4['uji_vektor_acuan']['jumlah_beda_label_vs_py_f32']),'CocokAsli':str(m4['uji_vektor_acuan']['cocok_label_asli_d2']),'LatP':fmt(m4['waktu_inferensi']['p95_us'],0),'PesanUnik':num(i2['emqx_listener_counts']['total_unique']),'DurasiKontinu':fmt(i2['duration_minutes'],2)}
(root/'nilai.tex').write_text('% Generated from pin 7b1ebf2.\n'+''.join('\\newcommand{\\'+k+'}{'+v+'}\n' for k,v in mac.items()))
print('Tabel dan makro dibangkitkan dari JSON; checksum manifes cocok.')
# Expand row macros safely inside LaTeX alignments.
def macname(name): return 'Rows'+name.capitalize()
pieces=[]
for p in sorted(out.glob('*.tex')):
    if p.stem == 'rows': continue
    lines=p.read_text().splitlines()
    body='\n'.join(lines[1:])
    pieces.append('\\newcommand{\\'+macname(p.stem)+'}{%\n'+body+'%\n}\n')
(out/'rows.tex').write_text(''.join(pieces),encoding='utf-8')
