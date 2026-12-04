---
title: "presentedItemDidResolveConflict(_:)"
path: /documentation/foundation/nsfilepresenter/presenteditemdidresolveconflict(_:)
url: https://developer.apple.com/documentation/foundation/nsfilepresenter/presenteditemdidresolveconflict(_:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# presentedItemDidResolveConflict(_:)

*Instance Method*

Tells the delegate that some other entity resolved a version conflict for the presenter’s file or file package.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func presentedItemDidResolveConflict(_ version: NSFileVersion)
```

## Parameters

- `version`: The version object containing the conflicting change.

## Discussion

Your delegate can use this method to respond to the resolution of a version conflict by a different file presenter. This might occur if a version of your application running on another device resolves the conflict first. You might then use this method to update your user interface to indicate that there is no longer a conflict.

## See Also

### Responding to Version Changes

- [`presentedItemDidGain(_:)`](presenteditemdidgain(__)~01a3b5.md) — Tells the delegate that a new version of the file or file package was added.
- [`presentedItemDidLose(_:)`](presenteditemdidlose(__)~2cf00f.md) — Tells the delegate that a version of the file or file package was removed.
- [`presentedSubitem(at:didGain:)`](presentedsubitem(at_didgain_)~b50e23.md) — Tells the delegate that the item inside the presented directory gained a new version.
- [`presentedSubitem(at:didLose:)`](presentedsubitem(at_didlose_)~57d6de.md) — Tells the delegate that the item inside the presented directory lost an existing version.
- [`presentedSubitem(at:didResolve:)`](presentedsubitem(at_didresolve_)~b3b7e7.md) — Tells the delegate that the item inside the presented directory had a version conflict resolved by an outside entity.
