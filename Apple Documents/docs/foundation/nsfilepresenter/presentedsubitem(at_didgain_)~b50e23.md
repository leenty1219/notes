---
title: "presentedSubitem(at:didGain:)"
path: /documentation/foundation/nsfilepresenter/presentedsubitem(at:didgain:)
url: https://developer.apple.com/documentation/foundation/nsfilepresenter/presentedsubitem(at:didgain:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# presentedSubitem(at:didGain:)

*Instance Method*

Tells the delegate that the item inside the presented directory gained a new version.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func presentedSubitem(at url: URL, didGain version: NSFileVersion)
```

## Parameters

- `url`: The URL of the item inside the presented directory that gained a new version. The item need not be at the top level of the presented directory but may itself be inside a nested subdirectory.
- `version`: The file version object containing information about the new file version.

## Discussion

Your delegate can use this method to determine how to incorporate data from the new version of the item. This might involve incorporating the version silently or asking the user about how to proceed.

## See Also

### Responding to Version Changes

- [`presentedItemDidGain(_:)`](presenteditemdidgain(__)~01a3b5.md) — Tells the delegate that a new version of the file or file package was added.
- [`presentedItemDidLose(_:)`](presenteditemdidlose(__)~2cf00f.md) — Tells the delegate that a version of the file or file package was removed.
- [`presentedItemDidResolveConflict(_:)`](presenteditemdidresolveconflict(__)~2d94ca.md) — Tells the delegate that some other entity resolved a version conflict for the presenter’s file or file package.
- [`presentedSubitem(at:didLose:)`](presentedsubitem(at_didlose_)~57d6de.md) — Tells the delegate that the item inside the presented directory lost an existing version.
- [`presentedSubitem(at:didResolve:)`](presentedsubitem(at_didresolve_)~b3b7e7.md) — Tells the delegate that the item inside the presented directory had a version conflict resolved by an outside entity.
