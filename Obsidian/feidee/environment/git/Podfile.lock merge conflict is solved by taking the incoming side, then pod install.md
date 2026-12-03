---
id: 01M8WWT11B73NKBY66854REN88
type: procedure
created: 2026-12-03
updated: 2026-12-03
---

CocoaPods 1.16.2 refuses a Podfile.lock with conflict markers. For release merges, git checkout --theirs Podfile.lock, then pod install. pod install appends a group:../.share/Pods/Pods.xcodeproj FileRef to MyMoney.xcworkspace/contents.xcworkspacedata; that is a local artifact, keep it unstaged and out of the merge commit.
