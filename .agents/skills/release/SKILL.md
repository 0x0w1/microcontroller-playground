---
name: release
description: git과 GitHub CLI로 릴리즈 버전을 결정하고 develop에서 release/vX.Y.Z 브랜치를 만든 뒤 main으로 PR을 생성/머지하고 버전 태그를 생성해 push한 다음 GitHub draft Release를 확인해 publish해야 할 때 사용한다. 사용자가 release, 버전 태그, vX.Y.Z, major/minor/patch 릴리즈를 요청할 때 사용한다.
---

# 릴리즈 태그

`develop`에서 `release/vX.Y.Z` 브랜치를 만들고, 이 브랜치를 `main`으로 머지하는 PR 흐름으로 릴리즈하는 스킬이다. 태그 push 후 GitHub Actions의 release-drafter가 생성하는 draft Release를 확인하고 publish까지 수행한다.

## 절차

### 0. gh 인증 확인

`gh` CLI가 `0x0w1` 계정으로 인증되어 있는지 확인한다.

```bash
gh auth status
```

`0x0w1` 계정이 아니면 사용자에게 안내하고 중단한다.

### 1. 최신 상태 확인

원격 상태와 태그를 확인한다. 네트워크가 필요한 명령은 실행 환경의 승인 규칙을 따른다.

```bash
git fetch origin
git tag --sort=-v:refname | head -5
```

마지막 릴리즈 버전을 사용자에게 보여준다.

```text
현재 최신 버전: vX.Y.Z (또는 태그 없음)
```

### 2. 라벨 확인 및 생성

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

없는 라벨은 `gh label create`로 생성한다. 위 6개 외의 라벨 삭제가 필요하면 삭제 대상 목록을 먼저 보여주고 명시적으로 확인을 받은 뒤 `gh label delete`를 사용한다.

### 3. 버전 결정

사용자 요청의 인자를 분석하여 버전을 결정한다.

- `major`: 최신 버전에서 major 증가. 예: `v0.1.2` -> `v1.0.0`
- `minor`: 최신 버전에서 minor 증가. 예: `v0.1.2` -> `v0.2.0`
- `patch`: 최신 버전에서 patch 증가. 예: `v0.1.2` -> `v0.1.3`
- `vX.Y.Z` 또는 `X.Y.Z`: 해당 버전을 그대로 사용하고 `v` 접두사를 자동 추가한다.
- 인자 없음 또는 특별한 버전 지시 없음: `patch`를 자동 증가한다.

최신 태그가 없으면 `v0.1.0`으로 시작한다.

결정된 버전을 사용자에게 보여주고 확인을 받는다.

```text
현재 최신 버전: vX.Y.Z
릴리즈 버전: vA.B.C
진행할까요?
```

### 4. 버전 타입 판별

현재 최신 버전과 비교하여 버전 타입을 판별한다.

- major가 증가했으면 `major`
- minor가 증가했으면 `minor`
- patch가 증가했으면 `patch`

### 5. release 브랜치 생성

릴리즈는 `develop`의 현재 내용을 복사한 `release/vA.B.C` 브랜치에서 진행한다.

```bash
git checkout develop
git pull origin develop
git checkout -b release/vA.B.C
git push -u origin release/vA.B.C
```

### 6. release -> main PR 생성 및 머지

`release/vA.B.C` 브랜치에서 `main`으로 PR을 생성한다. conflict가 없으면 merge 한다. conflict가 있으면 중단하고 충돌 파일과 다음 조치가 필요함을 사용자에게 보고한다.

```bash
gh pr create --base main --head release/vA.B.C --title "release/vA.B.C" --body "## Release vA.B.C" --label "<version-type>"
gh pr merge --merge
```

### 7. 로컬 동기화 및 태그 생성

```bash
git checkout main
git pull origin main
git tag vA.B.C
git push origin vA.B.C
```

### 8. draft Release 확인 및 publish

이 저장소는 `main` push 후 GitHub Actions의 release-drafter가 draft Release를 생성한다. 태그 push 직후에는 draft 문서 생성까지 시간이 걸릴 수 있으므로 최대 90초 동안 5초 간격으로 polling한다.

```bash
for i in {1..18}; do
  if gh release view vA.B.C --json tagName,name,isDraft,body,url > /tmp/release-vA.B.C.json 2>/dev/null; then
    break
  fi
  sleep 5
done
```

draft Release가 없으면 중단하고 사용자에게 draft가 생성되지 않았다고 보고한다. draft Release가 있으면 내용을 확인한다.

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

### 9. 완료

결과를 사용자에게 보여준다.

```text
릴리즈 완료: vA.B.C
태그 푸시 완료
GitHub Release publish 완료
```
