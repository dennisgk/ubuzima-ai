from pathlib import Path
for p in [*Path('crates').rglob('*.rs'),*Path('apps').rglob('*.rs')]:
 s=p.read_text(encoding='utf-8-sig');out=[];changed=0
 for line in s.splitlines(keepends=True):
  for _ in range(3):
   if any(c in line for c in ['\u00c3','\u00e2\u20ac','\u00c2']):
    try:new=line.encode('cp1252').decode('utf8')
    except (UnicodeEncodeError,UnicodeDecodeError):break
    if new!=line:line=new;changed+=1
   else:break
  out.append(line)
 if changed:p.write_text(''.join(out),encoding='utf8');print(p,'repaired',changed)
