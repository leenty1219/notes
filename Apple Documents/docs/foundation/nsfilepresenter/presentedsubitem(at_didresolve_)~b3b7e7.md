---
title: "presentedSubitem(at:didResolve:)"
path: /documentation/foundation/nsfilepresenter/presentedsubitem(at:didresolve:)
url: https://developer.apple.com/documentation/foundation/nsfilepresenter/presentedsubitem(at:didresolve:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# presentedSubitem(at:didResolve:)

*Instance Method*

Tells the delegate that the item inside the presented directory had a version conflict resolved by an outside entity.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func presentedSubitem(at url: URL, didResolve version: NSFileVersion)
```

## Parameters

- `url`: The URL of the item inside the presented directory that was in conflict. The item need not be at the top level of the presented directory but may itself be inside a nested subdirectory.
- `version`: The version object containing the conflicting change.

## Discussion

Your delegate can use this method to respond to the resolution of a version conflict by a different file presenter. This might occur if a version of your application running on another device resolves the conflict first. You might then use this method to update your user interface to indicate that there is no longer a conflict.

## See Also

### Responding to Version Changes

- [`presentedItemDidGain(_:)`](presenteditemdidgain(__)~01a3b5.md) — Tells the delegate that a new version of the file or file package was added.
- [`presentedItemDidLose(_:)`](presenteditemdidlose(__)~2cf00f.md) — Tells the delegate that a version of the file or file package was removed.
- [`presentedItemDidResolveConflict(_:)`](presenteditemdidresolveconflict(__)~2d94ca.md) — Tells the delegate that some other entity resolved a version conflict for the presenter’s file or file package.
- [`presentedSubitem(at:didGain:)`](presentedsubitem(at_didgain_)~b50e23.md) — Tells the delegate that the item inside the presented directory gained a new version.
- [`presentedSubitem(at:didLose:)`](presentedsubitem(at_didlose_)~57d6de.md) — Tells the delegate that the item inside the presented directory lost an existing version.
