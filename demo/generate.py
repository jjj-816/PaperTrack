"""Generate a fully fictional workspace, with no external files or network inputs."""
import math
import os
import sys
import time
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED

root = Path(sys.argv[1] if len(sys.argv)>1 else "Moonbay Demo")
root.mkdir(parents=True, exist_ok=False)
title = "月湾群岛的夜色变化"
navy,teal,gold = "#233f56","#198c79","#e59b38"

def save(name,content,hour):
    path=root/name
    path.parent.mkdir(exist_ok=True,parents=True)
    if path.suffix==".docx":
        with ZipFile(path,"x",compression=ZIP_DEFLATED) as z:
            z.writestr("[Content_Types].xml",'<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>')
            z.writestr("_rels/.rels",'<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="doc" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>')
            paragraphs="".join(f"<w:p><w:r><w:t>{line}</w:t></w:r></w:p>" for line in content.splitlines())
            z.writestr("word/document.xml",'<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>'+paragraphs+'</w:body></w:document>')
    else:
        path.write_text(content,encoding="utf-8")
    stamp=time.mktime((2025,5,1,10,0,0,0,0,-1))+hour*3600
    os.utime(path,(stamp,stamp))

for i,stage in enumerate(["初稿","修订观测方法","补充图表","统一图注"],1):
    save(f"01 汇总论文/{title}_V{i}.docx",f"{title}\nPaperTrack · 纯虚构演示文稿\n第 {i} 版 · {stage}\n月湾群岛由灯塔岛、纸船岛和萤石岛组成。我们用虚构的亮度指数描绘群岛入夜后的变化。\n所有数值均为演示生成，不能作为研究依据。",i*24)
for i,name in enumerate(["第一章","第二章","第三章","第七章","附录 A"]):
    topic=["月湾群岛概况","观测样点","亮度变化","季节对照","符号表"][i]
    save(f"02 论文章节/{name}/{topic}.md",f"# {topic}\n\n本节用于演示文档历史。岛屿、时间与数据均为虚构。\n",[23,41,92,85,35][i])
save("90 归档文档/观测计划.md","# 虚构的月湾观测计划\n\n此文件用于演示取消归档。",1)

def chart(num,label,version):
    items=[f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 600 340" width="600" height="340"><rect width="600" height="340" fill="#fafbf9"/><g font-family="Microsoft YaHei, sans-serif" fill="{navy}"><text x="32" y="43" font-size="23" font-weight="bold">{label}</text><text x="566" y="42" font-size="15" text-anchor="end">MOONBAY / 0{num}</text>']
    if num==1:
        for x,y,c,k in [(128,165,teal,0),(306,216,gold,1),(472,133,"#527ea3",2)]:
            for r in [1.45,1.2,1]:
                points=' '.join(f'{x+66*r*math.cos(t)*(1+.14*math.sin(3*t+k)):.1f},{y+43*r*math.sin(t)*(1+.25*math.cos(4*t)):.1f}' for t in (j*.06283 for j in range(100)))
                items.append(f'<polygon points="{points}" fill="{c}" fill-opacity="{.85 if r==1 else .08}" stroke="{c}" stroke-width="1"/>')
            items.append(f'<circle cx="{x}" cy="{y}" r="6" fill="white"/><text x="{x}" y="{y+22}" text-anchor="middle" fill="white" font-size="16">{["灯塔岛","萤石岛","纸船岛"][k]}</text>')
    elif num==4:
        for j in range(8):
            for k in range(16):
                level=(math.sin(k/3+j*.5)+1)*.43+.12
                items.append(f'<rect x="{45+k*32}" y="{76+j*26}" width="29" height="23" rx="3" fill="{teal if k<10 else gold}" opacity="{level}"/>')
    else:
        for j in range(5):
            items.append(f'<path d="M48 {76+49*j}h510" stroke="#dfe7e6"/><text x="21" y="{80+49*j}" font-size="13">{80-j*20}</text>')
        for k,c in enumerate([teal,gold,"#547daf"][:2 if num==3 and version==1 else 3]):
            points=[]
            for j in range(10):
                x=62+j*52
                y=int(133+k*35+32*math.sin(j*.7+k+num)+12*math.sin(j*1.7+version))
                points.append(f"{x},{y}")
                if num in (2,5):
                    items.append(f'<rect x="{x+k*12-10}" y="{y}" width="10" height="{272-y}" fill="{c}" rx="2"/>')
                else:
                    items.append(f'<circle cx="{x}" cy="{y}" r="5" fill="{c}"/>')
            if num not in (2,5):
                items.append(f'<polyline points="{" ".join(points)}" fill="none" stroke="{c}" stroke-width="4"/>')
    items.append('<text x="32" y="316" fill="#667975" font-size="15">虚构数据 · 仅作演示</text></g></svg>')
    return ''.join(items)

for i,(chapter,number,label) in enumerate([("第一章","1.1","群岛观测点"),("第二章","2.1","样点亮度分布"),("第三章","3.1","入夜后的亮度曲线"),("第三章","3.2","时段热力图"),("第七章","7.1","季节对照"),("附录 A","8.1","观测误差示意")],1):
    for version in range(1,3 if i==3 else 2):
        save(f"03 论文插图/{chapter}/图{number}_{label}_V{version}.svg",chart(i,label,version),[51,72,81,79,70,31][i-1]+version*6)
print("Created Moonbay Demo")
