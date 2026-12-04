---
title: "presentedItemDidMove(to:)"
path: /documentation/foundation/nsfilepresenter/presenteditemdidmove(to:)
url: https://developer.apple.com/documentation/foundation/nsfilepresenter/presenteditemdidmove(to:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# presentedItemDidMove(to:)

*Instance Method*

Tells your object that the presented item moved or was renamed.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func presentedItemDidMove(to newURL: URL)
```

## Parameters

- `newURL`: The URL containing the new path to the presented item.

## Discussion

Use this method to update the value returned by the [`presentedItemURL`](presenteditemurl.md) property of your object.

## See Also

### Related Documentation

- [`presentedItemURL`](presenteditemurl.md) — The URL of the presented file or directory.

### Handling Changes to Files

- [`savePresentedItemChanges(completionHandler:)`](savepresenteditemchanges(completionhandler_)~a270ba.md) — Tells your object to save any unsaved changes for the presented item.
- [`accommodatePresentedItemDeletion(completionHandler:)`](accommodatepresenteditemdeletion(completionhandler_)~1a7f2b.md) — Tells your object that its presented item is about to be deleted.
- [`presentedItemDidChange()`](presenteditemdidchange().md) — Tells your object that the presented item’s contents or attributes changed.
