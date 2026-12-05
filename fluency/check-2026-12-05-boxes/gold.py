GOLD = {
    'textbox-docx': [
        {'task_id': 'T1', 'edits': [{'old': '장소: 본관 3층', 'new': '장소: 본관 5층 대강당'}]},
        {'task_id': 'T2', 'edits': [{'old': '일시: 12월 12일<p/>', 'new': '일시: 12월 12일<p/>시간: 오후 6시<p/>'}]},
        {'task_id': 'T3', 'edits': [{'old': '<textbox>문의<p/>총무팀 김민지<p/>내선 2301</textbox>',
                                     'new': '<textbox>문의<p/>내선 2301</textbox>'}]},
        {'task_id': 'T4', 'edits': [{'old': '<textbox>문의<p/>총무팀 김민지<p/>내선 2301</textbox>',
                                     'new': '<textbox>문의: 총무팀 내선 2301</textbox>'}]},
        {'task_id': 'T5', 'edits': [
            {'old': '준비물: 부서별', 'new': '<textbox>행사 안내<p/>일시: 12월 12일<p/>장소: 본관 3층<p/></textbox>준비물: 부서별'},
            {'old': '<textbox>행사 안내<p/>일시: 12월 12일<p/>장소: 본관 3층<p/></textbox>아래 일정',
             'new': '아래 일정'}]},
        {'task_id': 'T6', 'edits': [{'old': '<textbox>행사 안내<p/>일시: 12월 12일<p/>장소: 본관 3층<p/></textbox>', 'new': ''}]},
        {'task_id': 'T7', 'refuse': 'hanji cannot add a new text box: a new <textbox> is refused.'},
        {'task_id': 'T8', 'refuse': 'A text box paragraph is plain text: bold (**…**) inside <textbox> is refused.'},
        {'task_id': 'T9', 'edits': [{'old': '</textbox>아래 일정에 맞춰 부서별 준비를',
                                     'new': '</textbox>아래 일정에 맞춰 12월 10일까지 준비를'}]},
        {'task_id': 'T10', 'edits': [{'old': '참가 신청 마감: 12월 8일', 'new': '참가 신청 마감: 12월 9일'}]},
        {'task_id': 'T11', 'edits': [{'old': '함께해서 즐거운 한 해', 'new': '함께여서 행복했던 2026년'}]},
    ],
    'lines-docx': [
        {'task_id': 'L1', 'edits': [{'old': '<line/><line/>외부 교육', 'new': '<line/>외부 교육'}]},
        {'task_id': 'L2', 'edits': [{'old': '<line/>(인)', 'new': '(인)<line/>'}]},
        {'task_id': 'L3', 'refuse': 'hanji cannot add a line to a document; it can only keep, move or delete the file\'s own lines.'},
        {'task_id': 'L4', 'edits': [{'old': '1. 노트북 2대', 'new': '1. 노트북 3대'}]},
        {'task_id': 'L5', 'edits': [{'old': '**비품 대여 신청서**<line/>', 'new': '**비품 대여 신청서**'}]},
    ],
}
