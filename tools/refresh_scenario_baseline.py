"""Refresh pinned hashes for the files named on the command line only; refuse if any other pinned file is stale."""
import hashlib,json,re,sys
p='docs/scenario-engine-baseline.json';s=open(p).read();d=json.loads(s)
stale={f:(h,hashlib.sha256(open(f,'rb').read()).hexdigest()) for f,h in d['source_sha256'].items()}
stale={f:v for f,v in stale.items() if v[0]!=v[1]}
print('stale:',list(stale));exp=set(sys.argv[1:])
if set(stale)!=exp: sys.exit(f'unexpected: {set(stale)^exp}')
for f,(a,b) in stale.items(): assert s.count(a)==1; s=s.replace(a,b)
open(p,'w').write(s)
