"""Recalculate reported quantitative results from bundled repository evidence.
This checks stored outputs, not a new hardware or training experiment.
"""
from pathlib import Path
import csv
import hashlib
import json
import math
import statistics

ROOT = Path(__file__).resolve().parent.parent
H = ROOT / 'bukti' / 'hasil'
def j(name):
    return json.loads((H / name).read_text(encoding='utf-8'))
def rows(name):
    with (H / name).open(newline='', encoding='utf-8') as f:
        return list(csv.DictReader(f))
def close(a, b, tolerance=5.1e-7):
    assert abs(a-b) <= tolerance, (a,b)
m=j('metrik_P2.json')
repeat=j('metrik_P2_jalan2.json')
for k in ('nested_cv_luar_B3_B7','uji_beku_B8_B10_gabungan','uji_beku_B8_B10_per_jarak'):
    assert m[k] == repeat[k], k
hsh=hashlib.sha256((H/'manifes_uji.json').read_bytes()).hexdigest()
assert hsh == (H/'manifes_uji.json.sha256').read_text().split()[0]
metrics=m['uji_beku_B8_B10_gabungan']['logreg']
cm=metrics['matriks_kerancuan']
n=sum(map(sum, cm))
f1=statistics.mean(2*cm[i][i]/(sum(cm[i])+sum(r[i] for r in cm)) for i in range(6))
ba=statistics.mean(cm[i][i]/sum(cm[i]) for i in range(6))
acc=sum(cm[i][i] for i in range(6))/n
for key,value in [('macro_f1',f1),('balanced_accuracy',ba),('accuracy',acc)]:
    close(value,metrics[key])
assert n==4364
batch=rows('skor_jarak_batch.csv')
for r,v in zip(batch,m['uji_beku_B8_B10_per_jarak']):
    assert r['batch_uji']=='B'+str(v['batch_uji'])
    assert int(r['jumlah_sampel'])==v['jumlah_sampel']
    for model in ('logreg','mlp'):
        close(float(r[model+'_macro_f1']),v[model]['macro_f1'])
        close(float(r[model+'_balanced_acc']),v[model]['balanced_accuracy'])
assert sum(int(r['jumlah_sampel']) for r in batch)==n
b=rows('uji_acuan_papan.csv')
b_diff=sum(r['label_py_f32']!=r['label_papan_i16'] for r in b)
b_actual=sum(r['label_asli']==r['label_papan_i16'] for r in b)
b_max=max(float(r['selisih_maks']) for r in b)
summary=j('ringkasan_m4.json')
expected=summary['uji_vektor_acuan']
assert (len(b),b_diff,b_actual,b_max)==tuple(expected[k] for k in ('jumlah_vektor','jumlah_beda_label_vs_py_f32','cocok_label_asli_d2','selisih_skor_maks_papan_vs_py_f32'))
x=sorted(int(r['latensi_us']) for r in rows('waktu_inferensi.csv'))
p95=x[math.ceil(.95*len(x))-1]
lat=summary['waktu_inferensi']
assert (len(x),x[0],statistics.median(x),p95,x[-1]) == tuple(lat[k] for k in ('jumlah_pengulangan','min_us','median_us','p95_us','maks_us'))
assert round(statistics.mean(x),2)==lat['rerata_us']
i=j('ringkasan_I2_30mnt.json')
c=i['emqx_listener_counts']
s=next(iter(i['esp32_seq_by_boot'].values()))
assert c['total_unique']==c['inference_unique']+c['health_unique']==s['max_seq']-s['min_seq']+1
assert s['missing_from_listener']==0
assert i['azure_5c_delta']['accepted_delta']-c['total_unique']==i['diff_azure_accepted_minus_5a_listener']
print('Checksum manifes cocok; hasil dua pelatihan identik.')
print(f'Holdout n={n}, Macro-F1={f1:.6f}, BalAcc={ba:.6f}, Accuracy={acc:.6f}; CSV per batch cocok dengan JSON.')
print(f'Papan n={len(b)}, beda label Python={b_diff}, cocok label asli={b_actual}, beda skor maks={b_max:.7f}.')
print(f'Latensi n={len(x)}, min={x[0]}, median={statistics.median(x)}, mean={statistics.mean(x):.3f}, p95={p95}, max={x[-1]} us.')
print(f"I2: ringkasan mencatat {c['total_unique']} pesan unik, {s['missing_from_listener']} celah seq, delta API {i['azure_5c_delta']['accepted_delta']}.")
print('Catatan: verifikasi aritmetika terhadap keluaran tersimpan; bukan pengujian ulang atau verifikasi jumlah baris permanen Cosmos DB.')
