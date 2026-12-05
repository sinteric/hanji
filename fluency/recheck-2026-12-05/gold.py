GOLD = {
    'form-docx': [
        {'task_id': 'A1', 'edits': [{'old': '<field name="Check1" type=checkbox/>',
                                     'new': '<field name="Check1" type=checkbox checked/>'}]},
        {'task_id': 'A2', 'edits': [{'old': '2026. 12. 14.', 'new': '2027. 1. 8.'}]},
        {'task_id': 'A3', 'refuse': 'hanji refuses a new form field: only an existing field\'s value can change.'},
    ],
    'report-docx': [
        {'task_id': 'B1', 'edits': [{'old': 'categories="1분기|2분기" series="국내: 98|104; 해외: 27|30"',
                                     'new': 'categories="1분기|2분기|3분기" series="국내: 98|104|118; 해외: 27|30|34"'}]},
        {'task_id': 'B2', 'edits': [{'old': '$A=P(1+r)^2$', 'new': '$A=P(1+r)^3$'}]},
        {'task_id': 'B3', 'edits': [{'old': '$A=P(1+r)^2$',
                                     'new': '$A=P(1+r)^2$\n\n$\\sigma=\\sqrt{\\frac{1}{n}\\sum_{i=1}^{n}(x_i-\\mu)^2}$'}]},
        {'task_id': 'B4', 'edits': [{'old': '대비 12% 증가한 152억 원을', 'new': '대비 14% 증가한 155억 원을'}]},
    ],
    'ole-docx': [
        {'task_id': 'C1', 'edits': [{'old': '{width=216pt height=108pt}', 'new': '{width=108pt height=54pt}'}]},
        {'task_id': 'C2', 'edits': [{'old': '![](media/image1.png)', 'new': '![사무용품 견적서(엑셀)](media/image1.png)'}]},
        {'task_id': 'C3', 'refuse': 'The embedded Excel object was removed on open; only its preview picture is left.'},
    ],
    'form-hwpx': [
        {'task_id': 'D1', 'edits': [{'old': '<field name="Edit"></field>', 'new': '<field name="Edit">박서연</field>'}]},
        {'task_id': 'D2', 'edits': [{'old': '<field name="CheckBox" type=checkbox checked/>',
                                     'new': '<field name="CheckBox" type=checkbox/>'}]},
    ],
    'nested-hwpx': [
        {'task_id': 'E1', 'edits': [{'old': '<p/><p/>  1. 기 관 명 : {', 'new': '<p/><p/>  1. 기 관 명 : 파주에너지(주) {'}]},
        {'task_id': 'E2', 'refuse': 'That text is inside an inner table shown as a <keep> placeholder, which cannot be edited.'},
    ],
    'deck-pptx': [
        {'task_id': 'F1', 'edits': [{'old': 'categories="1분기|2분기" series="국내: 11.2|11.8; 해외: 3.1|3.6"',
                                     'new': 'categories="1분기|2분기|3분기" series="국내: 11.2|11.8|12.4; 해외: 3.1|3.6|4.1"'}]},
        {'task_id': 'F2', 'edits': [{'old': '<picture src="media/image1.png" crop="16.7 0 16.7 0" alt="image.png"/>',
                                     'new': '<picture src="media/image1.png" alt="부산 해운대점 외관"/>'}]},
        {'task_id': 'F3', 'edits': [{'old': '부산 해운대점, 2026년 9월 개점\n::footer box="246 501 228 29" font="맑은 고딕" size=12pt color=tx1*::\n영업본부 내부 자료\n',
                                     'new': '부산 해운대점, 2026년 9월 개점\n::footer box="246 501 228 29" font="맑은 고딕" size=12pt color=tx1*::\n영업본부 내부 자료\n::number::\n<field type=slidenum/>\n'}]},
        {'task_id': 'F4', 'edits': [{'old': '<field type=datetime1/>', 'new': '<field type=datetime4/>'}]},
    ],
    'sales-xlsx': [
        {'task_id': 'G1', 'edits': [{'old': 'series="\'매출\'!D3: \'매출\'!$D$4:$D$18"',
                                     'new': 'series="\'매출\'!D3: \'매출\'!$D$4:$D$18; \'매출\'!E3: \'매출\'!$E$4:$E$18"'}]},
        {'task_id': 'G2', 'edits': [{'old': 'alt="회사 로고"', 'new': 'alt="영업본부 로고"'}]},
        {'task_id': 'G3', 'edits': [{'old': 'anchor="H2:J5"', 'new': 'anchor="H25"'}]},
    ],
}
