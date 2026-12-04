---
title: "forDeleting"
path: /documentation/foundation/nsfilecoordinator/writingoptions/fordeleting
url: https://developer.apple.com/documentation/foundation/nsfilecoordinator/writingoptions/fordeleting
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# forDeleting

*Type Property*

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var forDeleting: NSFileCoordinator.WritingOptions { get }
```

## Discussion

When this constant is specified, the file coordinator calls the [`accommodatePresentedItemDeletion(completionHandler:)`](../../nsfilepresenter/accommodatepresenteditemdeletion(completionhandler_)~1a7f2b.md) or [`accommodatePresentedSubitemDeletion(at:completionHandler:)`](../../nsfilepresenter/accommodatepresentedsubitemdeletion(at_completionhandler_)~6b24ce.md) method of relevant file presenters to give them a chance to make adjustments before the item is deleted.

## See Also

### Constants

- [`forMoving`](formoving.md)
- [`forMerging`](formerging.md)
- [`forReplacing`](forreplacing.md)
- [`contentIndependentMetadataOnly`](contentindependentmetadataonly.md) — Select this option when writing to change the file’s metadata only and not its contents.
