import struct,math,sys
D,T,d=sys.argv[1],int(sys.argv[2]),int(sys.argv[3])
b=open(D+"/df.bin","rb").read();f={};o=0
while o<len(b):
    tag=struct.unpack_from("<I",b,o)[0];o+=4
    f[tag]=struct.unpack_from("<%df"%(T*d),b,o);o+=4*T*d
b=open(D+"/di.bin","rb").read();i={};o=0
while o<len(b):
    tag=struct.unpack_from("<I",b,o)[0];o+=4
    v=[x/65536 for x in struct.unpack_from("<%dq"%d,b,o)];o+=8*d
    i.setdefault(tag,[]).extend(v)
for tag in sorted(f):
    a=f[tag];c=i[tag]
    err=[math.sqrt(sum((a[p*d+j]-c[p*d+j])**2 for j in range(d))/d) for p in range(T)]
    rms=[math.sqrt(sum(a[p*d+j]**2 for j in range(d))/d) for p in range(T)]
    rel=[e/max(r,1e-9) for e,r in zip(err,rms)]
    print(tag,"rel-rms-err mean %.4f max %.4f at pos %d; pos0 %.4f pos1 %.4f"%(sum(rel)/T,max(rel),rel.index(max(rel)),rel[0],rel[1]))
