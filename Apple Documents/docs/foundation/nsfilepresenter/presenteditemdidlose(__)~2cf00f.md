---
title: "presentedItemDidLose(_:)"
path: /documentation/foundation/nsfilepresenter/presenteditemdidlose(_:)
url: https://developer.apple.com/documentation/foundation/nsfilepresenter/presenteditemdidlose(_:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# presentedItemDidLose(_:)

*Instance Method*

Tells the delegate that a version of the file or file package was removed.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func presentedItemDidLose(_ version: NSFileVersion)
```

## Parameters

- `version`: The file version object containing information about the version that was removed.

## Discussion

Your delegate can use this method to determine how to handle the loss of the specified file version. You can try to revert the presented document to a previous version or you might want to prompt the user about how to proceed.

## See Also

### Responding to Version Changes

- [`presentedItemDidGain(_:)`](presenteditemdidgain(__)~01a3b5.md) — Tells the delegate that a new version of the file or file package was added.
- [`presentedItemDidResolveConflict(_:)`](presenteditemdidresolveconflict(__)~2d94ca.md) — Tells the delegate that some other entity resolved a version conflict for the presenter’s file or file package.
- [`presentedSubitem(at:didGain:)`](presentedsubitem(at_didgain_)~b50e23.md) — Tells the delegate that the item inside the presented directory gained a new version.
- [`presentedSubitem(at:didLose:)`](presentedsubitem(at_didlose_)~57d6de.md) — Tells the delegate that the item inside the presented directory lost an existing version.
- [`presentedSubitem(at:didResolve:)`](presentedsubitem(at_didresolve_)~b3b7e7.md) — Tells the delegate that the item inside the presented directory had a version conflict resolved by an outside entity.
