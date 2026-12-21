import sys,collections
R=collections.defaultdict(lambda: collections.defaultdict(lambda: collections.defaultdict(list)))
for l in open(sys.argv[1]):
    n,m,k,*v=l.split(); R[n][m][k].append([0.0 if x=='null' else float(x) for x in v])
off=R['off']
print('set        herd-civs gain up | mid civs≥5%: n gain | others | grass11 | starve x (worst) herders/gath | herders anim/K | tiles/person H F G  radius H F G | trade maps | people x | changed clans/land')
farm=set()
for m in off:
    for c in off[m]['C']:
        if c[5]>=.1: farm.add((m,c[0]))
for n in R:
    if '-v' in sys.argv and n!='off':
        for m in sorted(R[n]):
            for a,b in zip(R[n][m]['C'],off[m]['C']): print('  ',n,m,int(a[0]),'stand %.3f vs %.3f %+.3f an200 %.2f anAll %.2f hshare %.2f fields %.2f clans %d vs %d'%(a[1],b[1],a[1]-b[1],a[2],a[3],a[4],a[5],a[7],b[7]))
    H=[];M=[];O=[];G=[]
    st=[0,0,0,0];w=0;K=[[0]*4 for _ in range(3)];an=ca=0;tm=0;pp=[0,0];s=[0,0]
    for m in R[n]:
        for a,b in zip(R[n][m]['C'],off[m]['C']):
            g=a[8]-b[8]; (H if a[2]>=.1 else O).append(g)
            if a[2]>=.05: M.append(g)
            if (m,a[0]) not in farm: G.append(g)
        x=R[n][m]['M'][0]; y=off[m]['M'][0]
        for i in range(4): st[i]+=x[i]
        w=max(w,(x[1]/x[0])/(y[1]/y[0])); an+=x[5];ca+=x[6];tm+=x[4]>0;pp[0]+=x[7];pp[1]+=y[7]
        for i in range(3):
            for j in range(4): K[i][j]+=R[n][m]['K'][i][j]
        s[0]+=R[n][m]['S'][0][0]; s[1]+=R[n][m]['S'][0][2]
    yo=sum(off[m]['M'][0][1] for m in off)/sum(off[m]['M'][0][0] for m in off)
    allg=[a[8]-b[8] for m in R[n] for a,b in zip(R[n][m]['C'],off[m]['C'])]
    import statistics as S
    se=lambda L: S.pstdev(L)/max(1,len(L))**.5
    print('%-9s all %+.4f se %.4f | grass %+.4f se %.4f up %d of %d'%(n,sum(allg)/len(allg),se(allg),sum(G)/max(1,len(G)),se(G),sum(x>0 for x in G),len(G)),end=' || ')
    f=lambda L:'%2d %+.3f %2d'%(len(L),sum(L)/max(1,len(L)),sum(x>0 for x in L))
    nh=(st[1]-st[3])/max(1,st[0]-st[2])
    for i,k in enumerate(('herd','farm','gath')):
        t=[sum(R[n][m]['R'][i][j] for m in R[n]) for j in range(5)]; print(k,'reach '+'/'.join('%.0f%%'%(100*x/max(1,sum(t))) for x in t),end=' ')
    print('far3 %d unaligned herders %d'%tuple(sum(R[n][m]['W'][0][i] for m in R[n]) for i in (0,1)),end=' || ')
    print('%-10s %s | %s | %s | %s | %.2f (%.2f) %.3f/%.3f | %d %d/%d | %.2f %.2f %.2f  %.2f %.2f %.2f | %d | %.3f | %d %d'%(n,f(H),f(M),f(O),f(G),st[1]/st[0]/yo,w,st[3]/max(1,st[2]),nh,K[0][0],an,ca,*[k[2]/max(1e-9,k[1]) for k in K],*[k[3]/max(1,k[0]) for k in K],tm,pp[0]/pp[1],*s))
