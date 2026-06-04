---
name: release
description: git과 GitHub CLI로 릴리즈 버전을 결정하고 develop에서 release/vX.Y.Z 브랜치를 만든 뒤 main으로 PR을 생성/머지하고, 버전 라벨과 release-drafter draft Release를 검증한 다음 main 태그 생성과 GitHub Release publish까지 수행해야 할 때 사용한다. 사용자가 release, 릴리즈, 버전 태그, vX.Y.Z, major/minor/patch 릴리즈를 요청할 때 사용한다.
---

# 릴리즈 태그

`develop`에서 `release/vX.Y.Z` 브랜치를 만들고, 이 브랜치를 `main`으로 머지하는 PR 흐름으로 릴리즈하는 스킬이다. 이 저장소의 현재 release-drafter 워크플로는 자동 publish가 아니라 draft Release 생성을 담당하므로, main 머지 후 태그를 만들고 draft Release를 확인한 뒤 publish한다.

## 릴리즈 모델

- 릴리즈 브랜치는 `origin/develop`에서 만든다: `release/vX.Y.Z`.
- 릴리즈 PR은 `main`을 대상으로 한다.
- 릴리즈 PR은 일반 `chore` PR이 아니라 버전 승격 PR이다.
- 릴리즈 PR 제목은 `<patch|minor|major>: release vX.Y.Z` 형식을 사용한다.
- 릴리즈 PR에는 `patch`, `minor`, `major` 중 정확히 하나의 버전 라벨만 붙인다.
- `content`, `fix`, `chore` 라벨은 일반 변경 PR용이며 릴리즈 PR에는 붙이지 않는다.

## 안전 규칙

- `gh` CLI가 `0x0w1` 계정으로 인증되어 있는지 먼저 확인한다.
- 릴리즈 PR, 브랜치 push, 태그 push, GitHub Release publish, 라벨 확인/생성은 이 저장소의 원격 GitHub 작업으로 보고 프로젝트 작업에 포함한다.
- `/tmp` 계열 임시 파일은 릴리즈 확인용으로 사용할 수 있다. 그 외 저장소 바깥 경로를 수정해야 하면 대상 경로와 이유를 보고하고 사용자 허가를 받은 뒤 진행한다.
- 사용자 변경을 보존한다. 릴리즈 작업과 충돌할 수 있는 미커밋 변경이 있으면 중단하고 보고한다.
- force push, 브랜치 삭제, 라벨 삭제를 하지 않는다.
- `main`이나 `develop`에 직접 push하지 않는다.
- 이미 같은 버전의 태그, GitHub Release, 릴리즈 브랜치, 릴리즈 PR이 있는지 확인하고 재사용 가능 여부를 판단한다.
- PR 충돌, 실패한 체크, branch protection, 권한 문제가 있으면 머지하거나 publish하지 않고 중단한다.
- release-drafter 워크플로가 `publish: true`로 자동 publish/tag를 하도록 바뀐 저장소에서는 수동 태그 생성과 수동 Release publish를 하지 않는다. 이 저장소의 현재 절차는 수동 태그 생성 후 draft publish다.

## 절차

### 0. 상태와 인증 확인

```bash
git status --short --branch
gh auth status
git fetch origin --prune --tags
```

`gh` CLI가 `0x0w1` 계정이 아니면 사용자에게 안내하고 중단한다. 작업 브랜치나 미커밋 변경이 있으면 릴리즈 작업에 영향을 주는지 판단하고, 영향을 줄 수 있으면 중단한다.

### 1. release-drafter 구성 확인

다음 파일이 있는지 확인한다.

```text
.github/drafter-config.yaml
.github/workflows/drafter.yaml
```

`drafter.yaml`에 `publish: true`가 있으면 release-drafter가 publish/tag를 담당하는 자동 발행 구성으로 간주한다. 현재 저장소처럼 `publish: true`가 없으면 draft 생성 후 수동 publish 절차를 따른다.

### 2. 기존 릴리즈 상태 점검

```bash
git tag --sort=-v:refname | head -5
git branch --list "release/vX.Y.Z"
git branch --remotes --list "origin/release/vX.Y.Z"
gh pr list --state open --base main --head "release/vX.Y.Z"
gh release view vX.Y.Z --json tagName,name,isDraft,url
```

같은 버전의 태그나 published Release가 이미 있으면 중단한다. 같은 release 브랜치나 PR이 있으면 새로 만들지 말고 재사용 가능 여부를 보고한다.

### 3. 라벨 확인 및 생성

필요한 라벨 6개가 GitHub 리포에 존재하는지 확인하고, 없으면 생성한다.

```bash
gh label list
```

필요한 라벨:

- `major`: 버전, 색상 `#FF0000`
- `minor`: 버전, 색상 `#FFA500`
- `patch`: 버전, 색상 `#0E8A16`
- `content`: 새 문서/콘텐츠, 색상 `#1D76DB`
- `fix`: 오류 수정, 색상 `#D93F0B`
- `chore`: 설정/유지보수, 색상 `#EDEDED`

없는 라벨은 `gh label create`로 생성한다. 위 6개 외의 라벨 삭제가 필요하면 삭제 대상 목록을 먼저 보여주고 명시적으로 확인을 받은 뒤에만 삭제한다.

### 4. 버전 결정

사용자 요청의 인자를 분석하여 버전을 결정한다.

- `major`: 최신 버전에서 major 증가. 예: `v0.1.2` -> `v1.0.0`
- `minor`: 최신 버전에서 minor 증가. 예: `v0.1.2` -> `v0.2.0`
- `patch`: 최신 버전에서 patch 증가. 예: `v0.1.2` -> `v0.1.3`
- `vX.Y.Z` 또는 `X.Y.Z`: 해당 버전을 그대로 사용하고 `v` 접두사를 자동 추가한다.
- 인자 없음 또는 특별한 버전 지시 없음: `patch`를 자동 증가한다.

최신 태그가 없으면 `v0.1.0`으로 시작한다. 결정된 버전은 반드시 `vX.Y.Z` 형식이어야 한다.

```text
현재 최신 버전: vX.Y.Z
릴리즈 버전: vA.B.C
버전 타입: patch|minor|major
```

### 5. 버전 타입 판별

현재 최신 버전과 비교하여 릴리즈 PR 라벨과 제목에 사용할 버전 타입을 판별한다.

- major가 증가했으면 `major`
- minor가 증가했으면 `minor`
- patch가 증가했으면 `patch`

명시 버전이 최신 태그보다 낮거나 같으면 중단한다. 사용자가 요청한 타입과 계산된 타입이 다르면 중단하고 확인한다.

### 6. release 브랜치 생성

릴리즈는 `origin/develop`의 현재 내용을 복사한 `release/vA.B.C` 브랜치에서 진행한다.

```bash
git switch develop
git pull origin develop
git switch -c release/vA.B.C origin/develop
git push -u origin release/vA.B.C
```

브랜치가 이미 있으면 로컬/원격의 기준 커밋을 확인하고, 재사용할 수 있을 때만 사용한다. force push는 사용하지 않는다.

### 7. release -> main PR 생성 및 머지

`release/vA.B.C` 브랜치에서 `main`으로 PR을 생성하거나 기존 PR을 재사용한다.

```bash
gh pr create --base main --head release/vA.B.C --title "<patch|minor|major>: release vA.B.C" --body "## Release vA.B.C" --label "<patch|minor|major>"
```

PR에는 `patch`, `minor`, `major` 중 정확히 하나만 적용한다. 충돌이 없고 branch protection/checks가 허용하면 merge commit으로 머지한다.

```bash
gh pr merge --merge
```

### 8. 로컬 동기화 및 태그 생성

현재 저장소처럼 release-drafter가 자동 publish/tag를 하지 않는 구성에서는 main 머지 후 태그를 생성한다.

```bash
git switch main
git pull origin main
git tag vA.B.C
git push origin vA.B.C
```

태그가 이미 있으면 새로 만들지 않는다. `publish: true` 자동 발행 구성이면 이 단계는 건너뛰고 release-drafter 결과를 확인한다.

### 9. draft Release 확인 및 publish

이 저장소는 `main` push 후 GitHub Actions의 release-drafter가 draft Release를 생성한다. 생성까지 시간이 걸릴 수 있으므로 최대 90초 동안 5초 간격으로 polling한다.

```bash
for i in {1..18}; do
  if gh release view vA.B.C --json tagName,name,isDraft,body,url > /tmp/release-vA.B.C.json 2>/dev/null; then
    break
  fi
  sleep 5
done
```

draft Release가 없으면 중단하고 draft가 생성되지 않았다고 보고한다. draft Release가 있으면 내용을 확인한다.

```bash
gh release view vA.B.C --json tagName,name,isDraft,body,url
```

- `isDraft`가 `true`이고 `body`가 비어 있지 않으면 publish 한다.
- `body`가 비어 있거나 예상과 다르면 publish하지 않고 사용자에게 보고한다.
- 이미 publish된 Release라면 상태를 보고하고 추가 publish는 하지 않는다.

publish 명령:

```bash
gh release edit vA.B.C --draft=false --latest
```

### 10. 완료 보고

결과를 짧게 보고한다.

```text
릴리즈 완료: vA.B.C
release PR: URL
버전 라벨: patch|minor|major
태그 푸시: 완료
GitHub Release publish: 완료
```

실행하지 못한 명령, PR/체크/권한으로 막힌 단계, 사용자가 직접 처리해야 할 작업이 있으면 함께 보고한다.
