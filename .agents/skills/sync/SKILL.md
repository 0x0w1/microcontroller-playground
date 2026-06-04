---
name: sync
description: raw/ 데이터 변경을 분석해 wiki/ 문서를 생성 또는 업데이트하고, 관련 log.md 갱신 후 develop 기준 chore 브랜치에서 커밋하고 GitHub PR로 develop에 머지해야 할 때 사용한다. 사용자가 raw 데이터 동기화, wiki 자동 생성, raw-to-wiki sync를 요청할 때 사용한다.
---

# Raw -> Wiki 동기화

Raw 데이터 변경을 감지하여 Wiki 문서를 자동으로 생성/업데이트하고 git PR 흐름으로 반영하는 스킬이다.

## 프로젝트 경계

- 파일 생성/수정/삭제는 저장소 루트 내부의 raw/wiki/설정 파일로 제한한다.
- 이 저장소의 원격 GitHub PR/브랜치 작업과 `/tmp` 계열 임시 경로 사용은 프로젝트 작업으로 간주한다.
- 저장소 바깥 경로, 상위 디렉토리, 사용자 홈, 전역 설정, 다른 저장소나 마운트 볼륨을 수정해야 하면 대상 경로와 이유를 먼저 보고하고 사용자 허가를 받은 뒤 진행한다.

## 절차

### 1. 변경된 Raw 파일 탐색

`raw/` 디렉토리에서 다음 조건에 해당하는 파일을 찾는다.

- frontmatter의 `status`가 `draft`인 파일
- frontmatter가 없는 파일. 신규 추가된 것으로 간주한다.

각 파일의 내용과 경로를 분석하여 카테고리를 판별한다.

### 2. Wiki 매핑 분석

각 raw 파일에 대해 다음을 수행한다.

- 내용의 주제와 키워드를 분석한다.
- `wiki/`에서 동일 주제의 기존 문서가 있는지 확인한다.
- 기존 문서가 있으면 업데이트 대상으로, 없으면 신규 생성 대상으로 분류한다.
- 내용이 불충분하면 건너뜀 처리한다.

분석 결과를 사용자에게 보여주고 확인을 받는다.

```text
Raw -> Wiki 동기화 분석
─────────────────────────
[신규] raw/career/secondsyndrome/프로젝트A.md -> wiki/career/secondsyndrome/projects/프로젝트A.md
[업데이트] raw/career/secondsyndrome/Django경험.md -> wiki/career/secondsyndrome/tech-stack/django.md
[건너뜀] raw/research/메모.md (내용 불충분)

진행할까요?
```

### 3. Wiki 문서 생성/업데이트

사용자 확인 후 순서대로 처리한다.

신규 생성 시:
1. `_templates/wiki-article.md` 템플릿을 기반으로 한글 wiki 문서를 생성한다.
2. raw 내용을 정리하여 wiki 형식으로 작성한다.
3. frontmatter의 `sources`에 원본 raw 파일 경로를 기록한다.
4. 동일 내용의 영어 버전인 `.en.md` 파일을 생성한다.

업데이트 시:
1. 기존 wiki 문서를 읽는다.
2. raw에서 새로 추가된 내용을 기존 문서에 병합한다.
3. frontmatter의 `updated` 날짜를 갱신하고, `sources`에 새 raw 경로를 추가한다.
4. 영어 버전인 `.en.md` 파일도 동일하게 업데이트한다.

### 4. 기존 wiki 영향 분석

새로 생성/업데이트된 wiki 문서와 관련 있는 기존 wiki 문서를 확인한다.

- 관련 문서의 `## 관련 문서` 섹션에 새 문서 링크를 추가한다.
- 해당 카테고리의 `_index.md`에 새 항목을 추가한다.

### 5. Change Log 기록

해당 카테고리의 `log.md`에 변경 이력을 기록한다.

- 신규 문서: `[추가]` 항목
- 업데이트 문서: `[수정]` 항목
- `_index.md` 변경도 기록

### 6. Raw 상태 갱신

처리된 raw 파일의 frontmatter에서 `status`를 `migrated`로 변경한다.

### 7. 커밋 및 develop sync

develop에서 `chore/...` 작업 브랜치를 생성하고, 커밋 메시지는 `chore: `로 시작한다. 작업 후 GitHub PR을 통해 develop에 merge/sync 한다.

커밋 대상은 raw/wiki뿐 아니라 저장소 루트 내부의 관련 변경사항을 포함한다. 다음 경로의 추가/수정/삭제를 모두 스테이징한다. `.gitignore`에 등록된 파일은 자동 제외된다.

- `raw/`: 원본 데이터
- `wiki/`: 정리된 문서
- `.obsidian/`: Obsidian vault 공용 설정. `workspace*.json`, `plugins/`, `cache/`는 `.gitignore`로 제외되어야 한다.
- `.github/workflows/` 및 `.github/` 기타 설정
- `.claude/`: 커맨드/룰/스킬 등. 단 `.claude/worktrees/`는 제외한다.
- `_templates/`, `CLAUDE.md`, `.gitignore` 등 리포 루트의 관련 설정

명령어 예시:

```bash
git checkout develop
git pull origin develop
git checkout -b chore/<주제>-wiki-sync
git add -A
git status
git commit -m "chore: <주제> raw 데이터 및 wiki 문서 동기화"
git push -u origin chore/<주제>-wiki-sync
gh pr create --base develop --head chore/<주제>-wiki-sync --title "chore: <주제> raw/wiki sync" --body "## Summary\n- <요약>" --label chore
gh pr merge --merge --delete-branch
git checkout develop
git pull origin develop
```

`git status`에서는 민감 파일인 `.env`, `secrets.json` 등이 섞이지 않았는지 확인한다.

### 8. 결과 보고

```text
Wiki 동기화 완료
─────────────────
[신규] wiki/career/secondsyndrome/projects/프로젝트A.md (+영어)
[업데이트] wiki/career/secondsyndrome/tech-stack/django.md (+영어)
[건너뜀] raw/research/메모.md (내용 불충분)

처리: 2개 raw -> 2개 wiki 반영
```
