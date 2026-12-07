---
title: "forMerging"
path: /documentation/foundation/nsfilecoordinator/writingoptions/formerging
url: https://developer.apple.com/documentation/foundation/nsfilecoordinator/writingoptions/formerging
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# forMerging

*Type Property*

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var forMerging: NSFileCoordinator.WritingOptions { get }
```

## Discussion

When this constant is specified, the file coordinator calls the [`savePresentedItemChanges(completionHandler:)`](../../nsfilepresenter/savepresenteditemchanges(completionhandler_)~a270ba.md) method of relevant file presenters to give them a chance to save their changes before your code makes its changes.

## See Also

### Constants

- [`forDeleting`](fordeleting.md)
- [`forMoving`](formoving.md)
- [`forReplacing`](forreplacing.md)
- [`contentIndependentMetadataOnly`](contentindependentmetadataonly.md) — Select this option when writing to change the file’s metadata only and not its contents.
