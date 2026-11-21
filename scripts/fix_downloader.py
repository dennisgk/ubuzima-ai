from pathlib import Path
p=Path('scripts/download_all.py');s=p.read_text(encoding='utf-8-sig')
s=s.replace("m['revision']=info['sha'];", "previous={f['path']:f for f in m['files']} if m['revision']==info['sha'] else {};m['revision']=info['sha'];")
s=s.replace("dict(path=x['rfilename'],bytes=x.get('size',0),sha256=x.get('lfs',{}).get('sha256'),downloaded=False)","dict(previous.get(x['rfilename'],{}),path=x['rfilename'],bytes=x.get('size',0),sha256=x.get('lfs',{}).get('sha256'))")
s=s.replace("if '/adapter.' in '/'+name and '.kin.' not in name:","if (name.startswith('vocabs/') and name!='vocabs/kin.txt') or ('/adapter.' in '/'+name and '.kin.' not in name):")
s=s.replace("for attempt in range(3):\n    try:","for attempt in range(3):\n    offset=part.stat().st_size if part.exists() else 0\n    h=dict(headers)\n    if offset:h['Range']=f'bytes={offset}-'\n    try:")
s=s.replace("part.replace(dest)","if item['bytes'] and part.stat().st_size!=item['bytes']:raise ValueError('Incomplete file: expected '+str(item['bytes'])+' bytes, received '+str(part.stat().st_size))\n   part.replace(dest)")
p.write_text(s,encoding='utf8')
