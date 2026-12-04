---
title: "presentedItemDidGain(_:)"
path: /documentation/foundation/nsfilepresenter/presenteditemdidgain(_:)
url: https://developer.apple.com/documentation/foundation/nsfilepresenter/presenteditemdidgain(_:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# presentedItemDidGain(_:)

*Instance Method*

Tells the delegate that a new version of the file or file package was added.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func presentedItemDidGain(_ version: NSFileVersion)
```

## Parameters

- `version`: The file version object containing information about the new file version.

## Discussion

Your delegate can use this method to determine how to incorporate data from the new version of the file or file package. If the file has not been modified by your code, you might simply update to the new version quietly. However, if your application has its own changes, you might need to ask the user how to proceed.

## See Also

### Responding to Version Changes

- [`presentedItemDidLose(_:)`](presenteditemdidlose(__)~2cf00f.md) — Tells the delegate that a version of the file or file package was removed.
- [`presentedItemDidResolveConflict(_:)`](presenteditemdidresolveconflict(__)~2d94ca.md) — Tells the delegate that some other entity resolved a version conflict for the presenter’s file or file package.
- [`presentedSubitem(at:didGain:)`](presentedsubitem(at_didgain_)~b50e23.md) — Tells the delegate that the item inside the presented directory gained a new version.
- [`presentedSubitem(at:didLose:)`](presentedsubitem(at_didlose_)~57d6de.md) — Tells the delegate that the item inside the presented directory lost an existing version.
- [`presentedSubitem(at:didResolve:)`](presentedsubitem(at_didresolve_)~b3b7e7.md) — Tells the delegate that the item inside the presented directory had a version conflict resolved by an outside entity.
