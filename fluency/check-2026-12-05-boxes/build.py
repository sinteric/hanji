#!/usr/bin/env python3
import json
import os
import shutil
import subprocess
import sys
import zipfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, '..', '..'))
TARGET = os.environ.get('CARGO_TARGET_DIR', os.path.join(ROOT, 'target'))
HANJI = os.environ.get('HANJI', os.path.join(TARGET, 'debug', 'hanji'))

W = 'http://schemas.openxmlformats.org/wordprocessingml/2006/main'
R = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships'
RELS = 'http://schemas.openxmlformats.org/package/2006/relationships'
CT = 'http://schemas.openxmlformats.org/package/2006/content-types'
DOCX_MAIN = 'application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml'
OFFICE_DOC = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument'
A = 'http://schemas.openxmlformats.org/drawingml/2006/main'
WPS_URI = 'http://schemas.microsoft.com/office/word/2010/wordprocessingShape'
NS = (' xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006"'
      ' xmlns:o="urn:schemas-microsoft-com:office:office" xmlns:v="urn:schemas-microsoft-com:vml"'
      ' xmlns:w10="urn:schemas-microsoft-com:office:word"'
      ' xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing"'
      ' xmlns:wps="http://schemas.microsoft.com/office/word/2010/wordprocessingShape"')


def hanji(store, *args, check=True):
    p = subprocess.run([HANJI, '--store', store] + list(args), capture_output=True, text=True)
    if check and p.returncode != 0:
        sys.exit('hanji %s failed: %s%s' % (' '.join(args), p.stdout, p.stderr))
    return p


def hanji_json(store, *args):
    return json.loads(hanji(store, '--json', *args).stdout)


def write_zip(path, parts):
    with zipfile.ZipFile(path, 'w', zipfile.ZIP_DEFLATED) as z:
        for name, data in parts:
            info = zipfile.ZipInfo(name, date_time=(2026, 12, 5, 9, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED
            z.writestr(info, data)


def docx(path, body):
    parts = [
        ('[Content_Types].xml',
         '<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="%s">'
         '<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>'
         '<Default Extension="xml" ContentType="application/xml"/>'
         '<Override PartName="/word/document.xml" ContentType="%s"/></Types>' % (CT, DOCX_MAIN)),
        ('_rels/.rels',
         '<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="%s">'
         '<Relationship Id="rId1" Type="%s" Target="word/document.xml"/></Relationships>' % (RELS, OFFICE_DOC)),
        ('word/_rels/document.xml.rels',
         '<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="%s"/>' % RELS),
        ('word/document.xml',
         '<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="%s" xmlns:r="%s"%s>'
         '<w:body>%s<w:sectPr/></w:body></w:document>' % (W, R, NS, body)),
    ]
    write_zip(path, parts)


KO = '<w:rFonts w:hint="eastAsia"/>'


def run(text, bold=False):
    rpr = '<w:rPr>%s%s</w:rPr>' % (KO, '<w:b/>' if bold else '')
    return '<w:r>%s<w:t xml:space="preserve">%s</w:t></w:r>' % (rpr, text)


def para(*runs, ppr=''):
    return '<w:p>%s%s</w:p>' % (ppr, ''.join(runs))


def box_paras(texts):
    out = []
    for t in texts:
        if not t:
            out.append('<w:p><w:pPr><w:rPr>%s</w:rPr></w:pPr></w:p>' % KO)
            continue
        out.append('<w:p><w:pPr><w:rPr>%s</w:rPr></w:pPr><w:r><w:rPr>%s</w:rPr><w:t>%s</w:t></w:r></w:p>'
                   % (KO, KO, t))
    return ''.join(out)


T75 = ('<v:shapetype id="_x0000_t75" coordsize="21600,21600" o:spt="75" o:preferrelative="t" '
       'path="m@4@5l@4@11@9@11@9@5xe" filled="f" stroked="f"><v:stroke joinstyle="miter"/><v:formulas>'
       '<v:f eqn="if lineDrawn pixelLineWidth 0"/><v:f eqn="sum @0 1 0"/><v:f eqn="sum 0 0 @1"/>'
       '<v:f eqn="prod @2 1 2"/><v:f eqn="prod @3 21600 pixelWidth"/><v:f eqn="prod @3 21600 pixelHeight"/>'
       '<v:f eqn="sum @0 0 1"/><v:f eqn="prod @6 1 2"/><v:f eqn="prod @7 21600 pixelWidth"/>'
       '<v:f eqn="sum @8 21600 0"/><v:f eqn="prod @7 21600 pixelHeight"/><v:f eqn="sum @10 21600 0"/>'
       '</v:formulas><v:path o:extrusionok="f" gradientshapeok="t" o:connecttype="rect"/>'
       '<o:lock v:ext="edit" aspectratio="t"/></v:shapetype>')
T202 = ('<v:shapetype id="_x0000_t202" coordsize="21600,21600" o:spt="202" path="m,l,21600r21600,l21600,xe">'
        '<v:stroke joinstyle="miter"/><v:path gradientshapeok="t" o:connecttype="rect"/></v:shapetype>')
T136 = ('<v:shapetype id="_x0000_t136" coordsize="21600,21600" o:spt="136" adj="10800" '
        'path="m@7,l@8,m@5,21600l@6,21600e"><v:formulas><v:f eqn="sum #0 0 10800"/><v:f eqn="prod #0 2 1"/>'
        '<v:f eqn="sum 21600 0 @1"/><v:f eqn="sum 0 0 @2"/><v:f eqn="sum 21600 0 @3"/><v:f eqn="if @0 @3 0"/>'
        '<v:f eqn="if @0 21600 @1"/><v:f eqn="if @0 0 @2"/><v:f eqn="if @0 @4 21600"/><v:f eqn="mid @5 @6"/>'
        '<v:f eqn="mid @8 @5"/><v:f eqn="mid @7 @8"/><v:f eqn="mid @6 @7"/><v:f eqn="sum @6 0 @5"/>'
        '</v:formulas><v:path textpathok="t" o:connecttype="custom" '
        'o:connectlocs="@9,0;@10,10800;@11,21600;@12,10800" o:connectangles="270,180,90,0"/>'
        '<v:textpath on="t" fitshape="t"/><v:handles><v:h position="#0,bottomRight" xrange="6629,14971"/>'
        '</v:handles><o:lock v:ext="edit" text="t" shapetype="t"/></v:shapetype>')


def vml_canvas(texts):
    return ('<w:r><w:rPr>%s<w:noProof/></w:rPr><w:pict>%s<v:group id="_x0000_s1027" editas="canvas" '
            'style="width:162pt;height:99pt;mso-position-horizontal-relative:char;mso-position-vertical-relative:line" '
            'coordorigin="3834,5690" coordsize="2541,1553"><o:lock v:ext="edit" aspectratio="t"/>'
            '<v:shape id="_x0000_s1026" type="#_x0000_t75" style="position:absolute;left:3834;top:5690;width:2541;'
            'height:1553" o:preferrelative="f"><v:fill o:detectmouseclick="t"/><v:path o:extrusionok="t" '
            'o:connecttype="none"/><o:lock v:ext="edit" text="t"/></v:shape>%s<v:shape id="_x0000_s1028" '
            'type="#_x0000_t202" style="position:absolute;left:4012;top:5833;width:2187;height:1267">'
            '<v:textbox style="mso-next-textbox:#_x0000_s1028"><w:txbxContent>%s</w:txbxContent></v:textbox>'
            '</v:shape><w10:wrap type="none"/><w10:anchorlock/></v:group></w:pict></w:r>'
            % (KO, T75, T202, box_paras(texts)))


def wps_box(texts):
    inner = box_paras(texts)
    return ('<w:r><w:rPr>%s<w:noProof/></w:rPr><mc:AlternateContent><mc:Choice Requires="wps"><w:drawing>'
            '<wp:anchor distT="45720" distB="45720" distL="114300" distR="114300" simplePos="0" '
            'relativeHeight="251661312" behindDoc="0" locked="0" layoutInCell="1" allowOverlap="1">'
            '<wp:simplePos x="0" y="0"/><wp:positionH relativeFrom="column"><wp:posOffset>3886200</wp:posOffset>'
            '</wp:positionH><wp:positionV relativeFrom="paragraph"><wp:posOffset>0</wp:posOffset></wp:positionV>'
            '<wp:extent cx="1600200" cy="800100"/><wp:effectExtent l="0" t="0" r="19050" b="19050"/>'
            '<wp:wrapSquare wrapText="bothSides"/><wp:docPr id="2" name="Text Box 2"/><wp:cNvGraphicFramePr/>'
            '<a:graphic xmlns:a="%s"><a:graphicData uri="%s"><wps:wsp><wps:cNvSpPr txBox="1"/><wps:spPr>'
            '<a:xfrm><a:off x="0" y="0"/><a:ext cx="1600200" cy="800100"/></a:xfrm><a:prstGeom prst="rect">'
            '<a:avLst/></a:prstGeom><a:solidFill><a:srgbClr val="FFFFFF"/></a:solidFill><a:ln w="9525">'
            '<a:solidFill><a:srgbClr val="000000"/></a:solidFill><a:miter lim="800000"/><a:headEnd/><a:tailEnd/>'
            '</a:ln></wps:spPr><wps:txbx><w:txbxContent>%s</w:txbxContent></wps:txbx><wps:bodyPr rot="0" '
            'vert="horz" wrap="square" lIns="91440" tIns="45720" rIns="91440" bIns="45720" anchor="t" '
            'anchorCtr="0"><a:noAutofit/></wps:bodyPr></wps:wsp></a:graphicData></a:graphic></wp:anchor>'
            '</w:drawing></mc:Choice><mc:Fallback><w:pict><v:shape id="Text Box 2" o:spid="_x0000_s1030" '
            'type="#_x0000_t202" style="position:absolute;margin-left:306pt;margin-top:0;width:126pt;height:63pt;'
            'z-index:251661312;mso-position-horizontal-relative:text;mso-position-vertical-relative:text">'
            '<v:textbox><w:txbxContent>%s</w:txbxContent></v:textbox><w10:wrap type="square"/></v:shape>'
            '</w:pict></mc:Fallback></mc:AlternateContent></w:r>' % (KO, A, WPS_URI, inner, inner))


def vml_box(text):
    return ('<w:r><w:rPr>%s<w:noProof/></w:rPr><w:pict><v:shape id="_x0000_s1031" type="#_x0000_t202" '
            'style="position:absolute;margin-left:324pt;margin-top:2pt;width:117pt;height:22pt;z-index:251662336;'
            'mso-position-horizontal-relative:text;mso-position-vertical-relative:text" strokeweight=".5pt">'
            '<v:textbox><w:txbxContent>%s</w:txbxContent></v:textbox><w10:wrap type="square"/></v:shape>'
            '</w:pict></w:r>' % (KO, box_paras([text])))


def wordart(text):
    return ('<w:r><w:rPr>%s<w:noProof/></w:rPr><w:pict>%s<v:shape id="_x0000_i1032" type="#_x0000_t136" '
            'style="width:216pt;height:28.5pt" fillcolor="#c00000" stroked="f"><v:shadow on="t" color="#4d4d4d" '
            'opacity="52429f" offset=",3pt"/><v:textpath style="font-family:&quot;맑은 고딕&quot;;font-size:20pt;'
            'v-text-kern:t" trim="t" fitpath="t" string="%s"/></v:shape></w:pict></w:r>' % (KO, T136, text))


def textbox_docx(path):
    center = '<w:pPr><w:jc w:val="center"/></w:pPr>'
    body = ''.join([
        para(run('2026 송년 행사 계획', bold=True), ppr=center),
        para(wordart('함께해서 즐거운 한 해'), ppr=center),
        para(run('올해 송년 행사를 아래와 같이 진행합니다. 부서별로 참석 인원을 확인해 주십시오.')),
        para(vml_canvas(['행사 안내', '일시: 12월 12일', '장소: 본관 3층', '']),
             run('아래 일정에 맞춰 부서별 준비를 부탁드립니다.')),
        para(run('1. 1부 기념식: 대표이사 인사말, 우수 사원 시상')),
        para(run('2. 2부 만찬: 부서별 장기 자랑')),
        para(run('준비물: 부서별 장기 자랑 소품, 명찰')),
        para(run('행사 관련 문의는 총무팀으로 해 주십시오. '), wps_box(['문의', '총무팀 김민지', '내선 2301'])),
        para(run('참석 여부는 사내 게시판에 등록합니다. '), vml_box('참가 신청 마감: 12월 8일')),
        para(run('많은 참여 바랍니다.')),
    ])
    docx(path, body)


def vml_line(sid, z, y):
    return ('<w:r><w:rPr>%s<w:noProof/></w:rPr><w:pict><v:line id="_x0000_s%d" style="position:absolute;'
            'z-index:%d;mso-position-horizontal-relative:text;mso-position-vertical-relative:text" '
            'from="108pt,%spt" to="414pt,%spt" o:allowincell="f"/></w:pict></w:r>' % (KO, sid, z, y, y))


WPS_LINE = ('<w:r><w:rPr>%s<w:noProof/></w:rPr><mc:AlternateContent><mc:Choice Requires="wps"><w:drawing>'
            '<wp:anchor distT="0" distB="0" distL="114300" distR="114300" simplePos="0" relativeHeight="251659264" '
            'behindDoc="0" locked="0" layoutInCell="1" allowOverlap="1"><wp:simplePos x="0" y="0"/>'
            '<wp:positionH relativeFrom="column"><wp:posOffset>0</wp:posOffset></wp:positionH>'
            '<wp:positionV relativeFrom="paragraph"><wp:posOffset>330200</wp:posOffset></wp:positionV>'
            '<wp:extent cx="5486400" cy="0"/><wp:effectExtent l="0" t="0" r="19050" b="19050"/><wp:wrapNone/>'
            '<wp:docPr id="901" name="Straight Connector 901"/><wp:cNvGraphicFramePr/><a:graphic xmlns:a="%s">'
            '<a:graphicData uri="%s"><wps:wsp><wps:cNvCnPr/><wps:spPr><a:xfrm><a:off x="0" y="0"/>'
            '<a:ext cx="5486400" cy="0"/></a:xfrm><a:prstGeom prst="line"><a:avLst/></a:prstGeom><a:ln w="19050">'
            '<a:solidFill><a:srgbClr val="1F3864"/></a:solidFill></a:ln></wps:spPr><wps:bodyPr/></wps:wsp>'
            '</a:graphicData></a:graphic></wp:anchor></w:drawing></mc:Choice><mc:Fallback><w:pict>'
            '<v:line id="Straight Connector 901" style="position:absolute;z-index:251659264" from="0,26pt" '
            'to="6in,26pt" strokecolor="#1f3864" strokeweight="1.5pt"/></w:pict></mc:Fallback>'
            '</mc:AlternateContent></w:r>' % (KO, A, WPS_URI))


def cell(width, *paras):
    return '<w:tc><w:tcPr><w:tcW w:w="%d" w:type="dxa"/></w:tcPr>%s</w:tc>' % (width, ''.join(paras))


def row(label, *paras):
    return '<w:tr>%s%s</w:tr>' % (cell(2000, para(run(label, bold=True))), cell(7000, *paras))


def lines_docx(path):
    border = ''.join('<w:%s w:val="single" w:sz="4" w:space="0" w:color="auto"/>' % s
                     for s in ('top', 'left', 'bottom', 'right', 'insideH', 'insideV'))
    table = ('<w:tbl><w:tblPr><w:tblW w:w="9000" w:type="dxa"/><w:tblBorders>%s</w:tblBorders></w:tblPr>'
             '<w:tblGrid><w:gridCol w:w="2000"/><w:gridCol w:w="7000"/></w:tblGrid>%s</w:tbl>' % (border, ''.join([
                 row('신청 부서', para(run('영업본부 2팀'))),
                 row('대여 물품', para(vml_line(1041, 251660288, 22.8), vml_line(1040, 251659264, 40.8),
                                     vml_line(1039, 251658240, 58.8), run('1. 노트북 2대'))),
                 row('사용 목적', para(vml_line(1043, 251662336, 22.8), vml_line(1042, 251661312, 40.8),
                                     run('외부 교육 진행'))),
                 row('대여 기간', para(run('2026년 12월 14일 ~ 12월 18일'))),
                 row('서명', para(vml_line(1044, 251663360, 16.8), run('(인)'))),
             ])))
    body = ''.join([
        para(run('비품 대여 신청서', bold=True), WPS_LINE, ppr='<w:pPr><w:jc w:val="center"/></w:pPr>'),
        para(run('아래 칸을 채운 뒤 총무팀에 제출해 주십시오.')),
        table,
        para(run('※ 대여한 비품은 기간 종료 후 3일 이내에 반납합니다.')),
    ])
    docx(path, body)


def build(work):
    files = os.path.join(work, 'files')
    for d in (files, os.path.join(work, 'stores')):
        shutil.rmtree(d, ignore_errors=True)
        os.makedirs(d)
    units = {}

    def opened(unit, path):
        store = os.path.join(work, 'stores', unit)
        units[unit] = (store, hanji_json(store, 'open', path))

    p = os.path.join(files, 'year-end-event.docx')
    textbox_docx(p)
    opened('textbox-docx', p)

    p = os.path.join(files, 'equipment-loan.docx')
    lines_docx(p)
    opened('lines-docx', p)

    out = []
    for unit, (store, info) in units.items():
        r = hanji_json(store, 'read', info['doc_id'])
        human = hanji(store, 'read', info['doc_id']).stdout
        os.makedirs(os.path.join(HERE, 'seeds'), exist_ok=True)
        open(os.path.join(HERE, 'seeds', unit + '.txt'), 'w', encoding='utf-8').write(human)
        out.append({'unit': unit, 'doc': info['doc_id'], 'rev': r['revision'], 'format': info['format'],
                    'store': store, 'text': human})
    return out


def main():
    if len(sys.argv) != 2:
        sys.exit('usage: python3 build.py <workdir>')
    work = os.path.abspath(sys.argv[1])
    subprocess.run(['cargo', 'build', '--locked', '-q', '-p', 'hanji-cli'], cwd=ROOT, check=True)
    units = build(work)
    import prompts
    prompts.write(units)
    json.dump([{k: u[k] for k in ('unit', 'doc', 'rev', 'format')} for u in units],
              open(os.path.join(HERE, 'units.json'), 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    for u in units:
        print(u['unit'], u['doc'], 'rev', u['rev'], len(u['text'].splitlines()), 'lines')


if __name__ == '__main__':
    main()
