#!/usr/bin/env python3
"""Lossless deterministic GitHub-friendly partitioning of the sealed AR-018b trace.
No source rows or values are changed: joined gzip must match original SHA256."""
import gzip,hashlib,json,pathlib,shutil,subprocess,sys
BOOKS=[11,84,98,345]
EXPECTED="da9614522ecbd2b3fae0ba65850aa767d91ae37a74d80bcb2533d8713e416711"
def sha(path):
 h=hashlib.sha256()
 with open(path,"rb") as f:
  for piece in iter(lambda:f.read(1<<20),b""):h.update(piece)
 return h.hexdigest()
def split(inputfile,folder):
 assert sha(inputfile)==EXPECTED
 root=pathlib.Path(folder);root.mkdir(parents=True,exist_ok=True)
 parts={}
 for id in BOOKS:
  path=root/f"book-{id}.jsonl.gz"
  handle=open(path,"wb")
  parts[id]=(handle,gzip.GzipFile(filename="",fileobj=handle,mode="wb",compresslevel=9,mtime=0))
 rows={id:0 for id in BOOKS}
 try:
  with gzip.open(inputfile,"rb") as data:
   for line in data:
    item=json.loads(line)
    if item["stage"]=="seal": dest=BOOKS[0]
    elif item["stage"]=="summary":dest=BOOKS[-1]
    else:
     assert item["stage"] in ("state","stream")
     dest=item["book"]
     rows[dest]+=int(item["stage"]=="state")
    parts[dest][1].write(line)
 finally:
  for handle,zipper in parts.values():zipper.close();handle.close()
 assert rows=={11:3328,84:3328,98:2560,345:2560},rows
 print(json.dumps({"stage":"split","original_gzip_sha256":EXPECTED,
  "part_sha256":{str(id):sha(root/f"book-{id}.jsonl.gz") for id in BOOKS},
  "states":rows},sort_keys=True))
def join(folder,output):
 root=pathlib.Path(folder)
 with open(output,"wb") as sink:
  child=subprocess.Popen(["gzip","-n","-c"],stdin=subprocess.PIPE,stdout=sink)
  try:
   for id in BOOKS:
    with gzip.open(root/f"book-{id}.jsonl.gz","rb") as part:
     shutil.copyfileobj(part,child.stdin)
  finally:child.stdin.close()
  assert child.wait()==0
 digest=sha(output)
 assert digest==EXPECTED,(digest,EXPECTED)
 print(json.dumps({"stage":"join","original_gzip_sha256":digest,"match":True}))
if __name__=="__main__":
 assert len(sys.argv)==4,"split_trace.py split SOURCE_GZIP OUTPUT_FOLDER | join FOLDER OUTPUT_GZIP"
 if sys.argv[1]=="split":split(sys.argv[2],sys.argv[3])
 elif sys.argv[1]=="join":join(sys.argv[2],sys.argv[3])
 else:raise ValueError(sys.argv[1])
