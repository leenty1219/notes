---
title: "presentedSubitem(at:didLose:)"
path: /documentation/foundation/nsfilepresenter/presentedsubitem(at:didlose:)
url: https://developer.apple.com/documentation/foundation/nsfilepresenter/presentedsubitem(at:didlose:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# presentedSubitem(at:didLose:)

*Instance Method*

Tells the delegate that the item inside the presented directory lost an existing version.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func presentedSubitem(at url: URL, didLose version: NSFileVersion)
```

## Parameters

- `url`: The URL of the item inside the presented directory that lost a version. The item need not be at the top level of the presented directory but may itself be inside a nested subdirectory.
- `version`: The file version object containing information about the version that was removed.

## Discussion

Your delegate can use this method to determine how to handle the loss of the specified file version. For an old version, you might not have to do anything. However, if your application is currently using the lost version, you would need to update your application’s user interface or prompt the user about how to proceed.

## See Also

### Responding to Version Changes

- [`presentedItemDidGain(_:)`](presenteditemdidgain(__)~01a3b5.md) — Tells the delegate that a new version of the file or file package was added.
- [`presentedItemDidLose(_:)`](presenteditemdidlose(__)~2cf00f.md) — Tells the delegate that a version of the file or file package was removed.
- [`presentedItemDidResolveConflict(_:)`](presenteditemdidresolveconflict(__)~2d94ca.md) — Tells the delegate that some other entity resolved a version conflict for the presenter’s file or file package.
- [`presentedSubitem(at:didGain:)`](presentedsubitem(at_didgain_)~b50e23.md) — Tells the delegate that the item inside the presented directory gained a new version.
- [`presentedSubitem(at:didResolve:)`](presentedsubitem(at_didresolve_)~b3b7e7.md) — Tells the delegate that the item inside the presented directory had a version conflict resolved by an outside entity.
