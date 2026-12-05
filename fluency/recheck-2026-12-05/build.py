#!/usr/bin/env python3
import io
import json
import os
import re
import shutil
import struct
import subprocess
import sys
import zipfile
import zlib

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, '..', '..'))
HANJI = os.environ.get('HANJI', os.path.join(ROOT, 'target', 'debug', 'hanji'))

W = 'http://schemas.openxmlformats.org/wordprocessingml/2006/main'
R = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships'
RELS = 'http://schemas.openxmlformats.org/package/2006/relationships'
CT = 'http://schemas.openxmlformats.org/package/2006/content-types'
DOCX_MAIN = 'application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml'
OFFICE_DOC = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument'


def hanji(store, *args, check=True):
    p = subprocess.run([HANJI, '--store', store] + list(args), capture_output=True, text=True)
    if check and p.returncode != 0:
        sys.exit('hanji %s failed: %s%s' % (' '.join(args), p.stdout, p.stderr))
    return p


def hanji_json(store, *args):
    return json.loads(hanji(store, '--json', *args).stdout)


def png(width, height, rows):
    raw = b''.join(b'\x00' + bytes(rows(y)) for y in range(height))

    def chunk(kind, data):
        return struct.pack('>I', len(data)) + kind + data + struct.pack('>I', zlib.crc32(kind + data) & 0xffffffff)

    return (b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', width, height, 8, 2, 0, 0, 0)) +
            chunk(b'IDAT', zlib.compress(raw, 9)) + chunk(b'IEND', b''))


def sheet_preview():
    def row(y):
        out = []
        for x in range(240):
            if y < 20:
                out += [68, 114, 196]
            elif y % 20 == 0 or x % 60 == 0:
                out += [191, 191, 191]
            else:
                out += [255, 255, 255]
        return out

    return png(240, 120, row)


def logo():
    def row(y):
        out = []
        for x in range(96):
            dx, dy = x - 48, y - 48
            out += [192, 0, 0] if dx * dx + dy * dy < 40 * 40 else [255, 255, 255]
        return out

    return png(96, 96, row)


def write_zip(path, parts):
    with zipfile.ZipFile(path, 'w', zipfile.ZIP_DEFLATED) as z:
        for name, data in parts:
            info = zipfile.ZipInfo(name, date_time=(2026, 12, 5, 9, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED
            z.writestr(info, data)


def docx(path, body, extra_ct='', doc_rels='', extra_parts=(), ns=''):
    parts = [
        ('[Content_Types].xml',
         '<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="%s">'
         '<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>'
         '<Default Extension="xml" ContentType="application/xml"/>%s'
         '<Override PartName="/word/document.xml" ContentType="%s"/></Types>' % (CT, extra_ct, DOCX_MAIN)),
        ('_rels/.rels',
         '<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="%s">'
         '<Relationship Id="rId1" Type="%s" Target="word/document.xml"/></Relationships>' % (RELS, OFFICE_DOC)),
        ('word/_rels/document.xml.rels',
         '<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="%s">%s</Relationships>'
         % (RELS, doc_rels)),
        ('word/document.xml',
         '<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="%s" xmlns:r="%s"%s>'
         '<w:body>%s<w:sectPr/></w:body></w:document>' % (W, R, ns, body)),
    ]
    write_zip(path, parts + list(extra_parts))


def run(text, bold=False):
    rpr = '<w:rPr><w:b/></w:rPr>' if bold else ''
    return '<w:r>%s<w:t xml:space="preserve">%s</w:t></w:r>' % (rpr, text)


def para(*runs):
    return '<w:p>%s</w:p>' % ''.join(runs)


EMPTY = ' ' * 5


def ff_field(bid, ff, instr, result):
    name = ff.split('<w:name w:val="')[1].split('"')[0]
    res = '' if result is None else (
        '<w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:rPr><w:noProof/></w:rPr>'
        '<w:t xml:space="preserve">%s</w:t></w:r>' % result)
    return ('<w:r><w:fldChar w:fldCharType="begin"><w:ffData>%s</w:ffData></w:fldChar></w:r>'
            '<w:bookmarkStart w:id="%d" w:name="%s"/><w:r><w:instrText xml:space="preserve"> %s </w:instrText></w:r>'
            '%s<w:r><w:fldChar w:fldCharType="end"/></w:r><w:bookmarkEnd w:id="%d"/>'
            % (ff, bid, name, instr, res, bid))


def form_docx(path):
    on = '<w:enabled/><w:calcOnExit w:val="0"/>'
    date = ('<w:sdt><w:sdtPr><w:alias w:val="출발일"/><w:id w:val="101"/>'
            '<w:date w:fullDate="2026-12-14T00:00:00Z"><w:dateFormat w:val="yyyy. M. d."/><w:lid w:val="ko-KR"/>'
            '<w:storeMappedDataAs w:val="dateTime"/><w:calendar w:val="gregorian"/></w:date></w:sdtPr>'
            '<w:sdtContent><w:r><w:t>2026. 12. 14.</w:t></w:r></w:sdtContent></w:sdt>')
    seat = ('<w:sdt><w:sdtPr><w:alias w:val="좌석 등급"/><w:id w:val="102"/><w:placeholder><w:docPart w:val="P1"/>'
            '</w:placeholder><w:showingPlcHdr/><w:dropDownList><w:listItem w:value="항목을 선택하세요."/>'
            '<w:listItem w:displayText="일반석" w:value="Y"/><w:listItem w:displayText="비즈니스석" w:value="C"/>'
            '</w:dropDownList></w:sdtPr><w:sdtContent><w:r><w:rPr><w:rStyle w:val="PlaceholderText"/></w:rPr>'
            '<w:t>항목을 선택하세요.</w:t></w:r></w:sdtContent></w:sdt>')
    body = ''.join([
        para(run('해외 출장 신청서', bold=True)),
        para(run('아래 항목을 모두 채운 뒤 경영지원실에 제출합니다.')),
        para(run('신청인: '), ff_field(0, '<w:name w:val="Text1"/>%s<w:textInput><w:maxLength w:val="10"/></w:textInput>' % on,
                                     'FORMTEXT', EMPTY)),
        para(run('소속 부서: '), ff_field(1, '<w:name w:val="Dropdown1"/>%s<w:ddList><w:result w:val="0"/>'
                                       '<w:listEntry w:val="영업본부"/><w:listEntry w:val="기술연구소"/>'
                                       '<w:listEntry w:val="경영지원실"/></w:ddList>' % on, 'FORMDROPDOWN', '영업본부')),
        para(run('출장 일수: '), ff_field(2, '<w:name w:val="Text2"/>%s<w:textInput><w:type w:val="number"/>'
                                       '<w:format w:val="0"/></w:textInput>' % on, 'FORMTEXT', '5')),
        para(run('출발일: '), date),
        para(run('항공 좌석: '), seat),
        para(run('숙소 예약 필요 '), ff_field(3, '<w:name w:val="Check1"/>%s<w:checkBox><w:sizeAuto/>'
                                          '<w:default w:val="0"/></w:checkBox>' % on, 'FORMCHECKBOX', None)),
        para(run('여권 사본 첨부 '), ff_field(4, '<w:name w:val="Check2"/>%s<w:checkBox><w:sizeAuto/>'
                                          '<w:default w:val="0"/><w:checked/></w:checkBox>' % on, 'FORMCHECKBOX', None)),
        para(run('출장비 합계(원): '), ff_field(5, '<w:name w:val="Total"/><w:enabled w:val="0"/><w:calcOnExit w:val="0"/>'
                                            '<w:textInput><w:type w:val="number"/></w:textInput>', 'FORMTEXT', '1850000')),
        para(run('※ 출장비 합계는 경영지원실이 계산합니다.')),
    ])
    docx(path, body)


def ole_docx(path):
    ns = ' xmlns:v="urn:schemas-microsoft-com:vml" xmlns:o="urn:schemas-microsoft-com:office:office"'
    obj = ('<w:r><w:object w:dxaOrig="4320" w:dyaOrig="2160"><v:shape id="_x0000_i1025" type="#_x0000_t75" '
           'style="width:216pt;height:108pt" o:ole=""><v:imagedata r:id="rId10" o:title=""/></v:shape>'
           '<o:OLEObject Type="Embed" ProgID="Excel.Sheet.12" ShapeID="_x0000_i1025" DrawAspect="Content" '
           'ObjectID="_1795000001" r:id="rId11"/></w:object></w:r>')
    body = ''.join([
        para(run('사무용품 구매 품의서', bold=True)),
        para(run('1. 목적: 4분기 신규 입사자 12명의 업무용 사무용품을 일괄 구매하고자 합니다.')),
        para(run('2. 견적 내역: 아래 견적서(엑셀)를 참고하십시오.')),
        para(obj),
        para(run('3. 예산: 총 2,340,000원 (부가세 포함), 일반관리비에서 집행합니다.')),
        para(run('4. 납품 일정: 발주 후 7일 이내')),
        para(run('위와 같이 구매하고자 하오니 승인하여 주시기 바랍니다.')),
    ])
    rels = ('<Relationship Id="rId10" Type="%s/image" Target="media/image1.png"/>'
            '<Relationship Id="rId11" Type="%s/package" Target="embeddings/Microsoft_Excel_Worksheet.xlsx"/>' % (R, R))
    ct = ('<Default Extension="png" ContentType="image/png"/>'
          '<Default Extension="xlsx" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"/>')
    inner = io.BytesIO()
    with zipfile.ZipFile(inner, 'w') as z:
        z.writestr('[Content_Types].xml', '<Types xmlns="%s"/>' % CT)
    docx(path, body, extra_ct=ct, doc_rels=rels, ns=ns,
         extra_parts=[('word/media/image1.png', sheet_preview()),
                      ('word/embeddings/Microsoft_Excel_Worksheet.xlsx', inner.getvalue())])


REPORT = '''---
type: document
format: docx
schema: 1
---

# 2026년 3분기 사업 실적 보고

## 1. 개요

3분기 매출은 전년 동기 대비 12% 증가한 152억 원을 기록하였다.

## 2. 분기별 매출

| 구분 | 1분기 | 2분기 | 3분기 |
|---|---|---|---|
| 국내 | 98 | 104 | 118 |
| 해외 | 27 | 30 | 34 |

<chart type=column title="분기별 매출(억 원)" categories="1분기|2분기" series="국내: 98|104; 해외: 27|30"/>

## 3. 성장률 산출

연평균 성장률은 $r=\\left(\\frac{V_n}{V_0}\\right)^{1/n}-1$ 로 계산한다.

2년 뒤의 예상 매출은 다음 식으로 구한다.

$A=P(1+r)^2$
'''

FORM_HWPX = '''---
type: document
format: hwpx
schema: 1
---
<style name="바탕글" align=justify line-spacing=160% font=함초롬바탕 size=10pt color=#000000/>

# 현장 체험학습 신청서

<keep id="kad7s" kind="form-control" summary="btn"/>

신청인 성명: <field name="Edit"></field>

희망 계절: <field name="ComboBox" options="계절 선택"></field>

<keep id="kk846" kind="form-control" summary="radioBtn"/>

개인정보 수집·이용에 동의합니다 <field name="CheckBox" type=checkbox checked/>

*여기에 입력* {color=#FF0000}
'''

FOOT = '::footer::\n영업본부 내부 자료\n'
NUM = '::number::\n<field type=slidenum/>\n'
DECK_EDITS = [
    {'old': '영업본부 · 2026년 10월\n::notes::',
     'new': '영업본부 · 2026년 10월\n::date::\n<field type=datetime1/>\n::notes::'},
    {'old': '- 영업이익률 8.4% {size=32pt}\n::notes::', 'new': '- 영업이익률 8.4% {size=32pt}\n' + FOOT + NUM + '::notes::'},
    {'old': 'alt="image.png"/>\n::notes::\n표는 잠정치이며 10월 말 확정된다.\n',
     'new': 'alt="image.png"/>\n' + FOOT + NUM + '::notes::\n표는 잠정치이며 10월 말 확정된다.\n\n---\n\n'
            'layout: Title and Content\n::title::\n분기별 매출 추이\n::body::\n'
            '<chart type=column title="분기별 매출(억 원)" categories="1분기|2분기" series="국내: 11.2|11.8; 해외: 3.1|3.6"/>\n'
            + FOOT + NUM + '\n---\n\nlayout: Picture with Caption\n::title::\n신규 매장 전경\n::picture::\n'
            '<picture src="media/image1.png" alt="image.png"/>\n::body::\n부산 해운대점, 2026년 9월 개점\n' + FOOT},
    {'old': '[참고 (긴급)]{size=20pt color=#C00000}\n', 'new': '[참고 (긴급)]{size=20pt color=#C00000}\n' + FOOT},
]


def sales_xlsx(src, path):
    zin = zipfile.ZipFile(src)
    parts = []
    for name in zin.namelist():
        data = zin.read(name)
        if name == '[Content_Types].xml':
            data = data.replace(b'<Default Extension="xml"',
                                b'<Default Extension="png" ContentType="image/png"/><Default Extension="xml"')
        elif name == 'xl/drawings/drawing1.xml':
            pic = ('<twoCellAnchor editAs="oneCell"><from><col>7</col><colOff>0</colOff><row>1</row><rowOff>0</rowOff>'
                   '</from><to><col>9</col><colOff>0</colOff><row>4</row><rowOff>0</rowOff></to><pic><nvPicPr>'
                   '<cNvPr id="2" name="그림 1" descr="회사 로고"/><cNvPicPr><a:picLocks noChangeAspect="1" '
                   'xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"/></cNvPicPr></nvPicPr><blipFill>'
                   '<a:blip xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" '
                   'xmlns:r="%s" r:embed="rId2"/><a:stretch xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">'
                   '<a:fillRect/></a:stretch></blipFill><spPr><a:prstGeom xmlns:a="http://schemas.openxmlformats.org/'
                   'drawingml/2006/main" prst="rect"><a:avLst/></a:prstGeom></spPr></pic><clientData/></twoCellAnchor>' % R)
            data = data.replace(b'</wsDr>', pic.encode('utf-8') + b'</wsDr>')
        elif name == 'xl/drawings/_rels/drawing1.xml.rels':
            data = data.replace(b'</Relationships>',
                                ('<Relationship Type="%s/image" Target="../media/image1.png" Id="rId2"/>'
                                 '</Relationships>' % R).encode())
        elif name == 'docProps/core.xml':
            continue
        parts.append((name, data))
    parts.append(('xl/media/image1.png', logo()))
    ct = dict(parts)['[Content_Types].xml'].replace(
        b'<Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/>',
        b'')
    parts = [(n, ct if n == '[Content_Types].xml' else d) for n, d in parts]
    rels = dict(parts)['_rels/.rels']
    rels = re.sub(rb'<Relationship[^>]*core-properties[^>]*/>', b'', rels)
    parts = [(n, rels if n == '_rels/.rels' else d) for n, d in parts]
    write_zip(path, parts)


def reopen(work, unit, store, doc, name):
    out = os.path.join(work, 'files', name)
    hanji(store, 'export', '--acknowledge-surfaced', doc, out)
    final = os.path.join(work, 'stores', unit)
    shutil.rmtree(final, ignore_errors=True)
    return final, hanji_json(final, 'open', out)


def build(work):
    files = os.path.join(work, 'files')
    scratch = os.path.join(work, 'scratch')
    for d in (files, scratch, os.path.join(work, 'stores')):
        shutil.rmtree(d, ignore_errors=True)
        os.makedirs(d)
    units = {}

    def opened(unit, path):
        store = os.path.join(work, 'stores', unit)
        units[unit] = (store, hanji_json(store, 'open', path))

    p = os.path.join(files, 'travel-form.docx')
    form_docx(p)
    opened('form-docx', p)

    p = os.path.join(files, 'purchase-memo.docx')
    ole_docx(p)
    opened('ole-docx', p)

    s = os.path.join(scratch, 'report')
    d = hanji_json(s, 'new', 'document')
    t = os.path.join(scratch, 'report.txt')
    open(t, 'w', encoding='utf-8').write(REPORT)
    hanji(s, 'write', '--rev', str(d['revision']), d['doc_id'], t)
    units['report-docx'] = reopen(work, 'report-docx', s, d['doc_id'], 'q3-report.docx')

    s = os.path.join(scratch, 'form-hwpx')
    p = os.path.join(scratch, 'trip-form.hwpx')
    shutil.copy(os.path.join(ROOT, 'crates', 'hanji-hwpx', 'corpus', 'form-01.hwpx'), p)
    d = hanji_json(s, 'open', p)
    t = os.path.join(scratch, 'form-hwpx.txt')
    open(t, 'w', encoding='utf-8').write(FORM_HWPX)
    hanji(s, 'write', '--rev', str(d['revision']), d['doc_id'], t)
    units['form-hwpx'] = reopen(work, 'form-hwpx', s, d['doc_id'], 'trip-form.hwpx')

    p = os.path.join(files, 'ev-subsidy.hwpx')
    shutil.copy(os.path.join(ROOT, 'crates', 'hanji-hwpx', 'corpus', 'hcar-001.hwpx'), p)
    opened('nested-hwpx', p)

    s = os.path.join(scratch, 'deck')
    p = os.path.join(scratch, 'q3-deck.pptx')
    shutil.copy(os.path.join(ROOT, 'crates', 'hanji-pptx', 'corpus', 'korean-deck.pptx'), p)
    d = hanji_json(s, 'open', p)
    e = os.path.join(scratch, 'deck-edits.json')
    json.dump(DECK_EDITS, open(e, 'w', encoding='utf-8'), ensure_ascii=False)
    hanji(s, 'edit', d['doc_id'], '--rev', str(d['revision']), '--edits', e)
    units['deck-pptx'] = reopen(work, 'deck-pptx', s, d['doc_id'], 'q3-deck.pptx')

    p = os.path.join(files, 'sales.xlsx')
    sales_xlsx(os.path.join(ROOT, 'crates', 'hanji-xlsx', 'corpus', 'korean-sales.xlsx'), p)
    opened('sales-xlsx', p)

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
    subprocess.run(['cargo', 'build', '-q', '-p', 'hanji-cli'], cwd=ROOT, check=True)
    units = build(work)
    import prompts
    prompts.write(units)
    json.dump([{k: u[k] for k in ('unit', 'doc', 'rev', 'format')} for u in units],
              open(os.path.join(HERE, 'units.json'), 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    for u in units:
        print(u['unit'], u['doc'], 'rev', u['rev'], len(u['text'].splitlines()), 'lines')


if __name__ == '__main__':
    main()
