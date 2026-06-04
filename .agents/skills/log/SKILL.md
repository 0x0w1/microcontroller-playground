---
name: log
description: Wiki 변경 이력을 감지해 적절한 wiki/**/log.md에 기록하고 develop 기준 chore 브랜치에서 git add/commit 후 GitHub PR로 develop에 머지해야 할 때 사용한다. 사용자가 wiki 변경 로그 작성, log.md 업데이트, 최근 커밋 또는 스테이징된 wiki 변경 기록을 요청할 때 사용한다.
---

# Wiki 변경 로그

Wiki 변경 이력을 `log.md`에 기록하고 커밋하는 스킬이다.

## 프로젝트 경계

- 파일 생성/수정/삭제는 저장소 루트 내부의 wiki 로그와 관련 git 작업으로 제한한다.
- 이 저장소의 원격 GitHub PR/브랜치 작업과 `/tmp` 계열 임시 경로 사용은 프로젝트 작업으로 간주한다.
- 저장소 바깥 경로, 상위 디렉토리, 사용자 홈, 전역 설정, 다른 저장소나 마운트 볼륨을 수정해야 하면 대상 경로와 이유를 먼저 보고하고 사용자 허가를 받은 뒤 진행한다.

## 절차

### 1. 변경 감지

사용자가 특정 경로를 지정하면 해당 경로의 `log.md`만 업데이트한다. 지정이 없으면 최근 커밋, 스테이징 영역, 워킹트리에서 `wiki/` 하위 변경 파일을 감지한다.

```bash
git diff --name-only HEAD~1 -- wiki/
git diff --cached --name-only -- wiki/
git diff --name-only -- wiki/
```

변경된 파일이 없으면 사용자에게 안내하고 중단한다.

### 2. 대상 log.md 식별

변경된 wiki 파일의 상위 카테고리 디렉토리를 파악하여 해당 `log.md` 경로를 결정한다.

규칙:
- `wiki/<카테고리>/log.md`: 최상위 카테고리 로그. 예: `wiki/career/log.md`
- `wiki/<카테고리>/<하위>/log.md`: 하위 카테고리 로그. 예: `wiki/career/secondsyndrome/log.md`

변경된 파일이 속한 가장 가까운 카테고리 디렉토리의 `log.md`에 기록한다.
예: `wiki/career/secondsyndrome/projects/pyxis.md` -> `wiki/career/secondsyndrome/log.md`

### 3. log.md 포맷

`log.md`가 없으면 새로 생성한다. 기존 파일이 있으면 최신 항목을 상단에 추가한다.

```markdown
# Change Log

## YYYY-MM-DD

- [action] [[문서경로|문서명]] - 변경 요약
- [action] [[문서경로|문서명]] - 변경 요약

## YYYY-MM-DD

- ...
```

action 유형:
- `추가`: 새 문서 생성
- `수정`: 기존 문서 내용 변경
- `삭제`: 문서 삭제

### 4. 변경 요약 작성

각 파일의 변경 내용을 간결하게 1줄로 요약한다.

- 새 문서: 문서의 핵심 주제를 기술한다.
- 수정: 어떤 내용이 변경되었는지 기술한다.
- 삭제: 삭제 사유를 기술한다.

### 5. 커밋 및 develop sync

사용자가 커밋까지 요청했거나 문맥상 자동 커밋이 이 스킬의 목적이면 `develop`에서 `chore/...` 브랜치를 만들어 수행한다. 커밋 메시지는 `chore: `로 시작하고, GitHub PR을 통해 `develop`에 머지한다. 커밋 전에는 `git status`로 의도하지 않은 파일이 섞이지 않았는지 확인한다.

```bash
git checkout develop
git pull origin develop
git checkout -b chore/wiki-log-update
git add wiki/**/log.md
git commit -m "chore: wiki 변경 로그 업데이트"
git push -u origin chore/wiki-log-update
gh pr create --base develop --head chore/wiki-log-update --title "chore: wiki 변경 로그 업데이트" --body "## Summary\n- wiki 변경 로그 업데이트" --label chore
gh pr merge --merge --delete-branch
git checkout develop
git pull origin develop
```

### 6. 완료

업데이트된 `log.md` 목록과 기록된 항목 수를 사용자에게 보여준다.
