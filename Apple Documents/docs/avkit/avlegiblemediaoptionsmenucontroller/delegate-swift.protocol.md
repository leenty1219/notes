---
title: "AVLegibleMediaOptionsMenuController.Delegate"
path: /documentation/avkit/avlegiblemediaoptionsmenucontroller/delegate-swift.protocol
url: https://developer.apple.com/documentation/avkit/avlegiblemediaoptionsmenucontroller/delegate-swift.protocol
kind: protocol
module: AVKit
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+"
---

# AVLegibleMediaOptionsMenuController.Delegate

*Protocol*

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+

```swift
protocol Delegate : NSObjectProtocol
```

## Overview

Delegate protocol for AVLegibleMediaOptionsMenuController

Provides callbacks for caption preview display and enablement state changes.

## Topics

### Responding to menu changes

- [`legibleMenuController(_:didChange:)`](delegate-swift.protocol/legiblemenucontroller(__didchange_)~815d50.md)
- [`legibleMenuController(_:didRequestCaptionPreviewForProfileID:)`](delegate-swift.protocol/legiblemenucontroller(__didrequestcaptionpreviewforprofileid_)~8bb323.md)
- [`legibleMenuControllerDidRequestStoppingSubtitleCaptionPreview(_:)`](delegate-swift.protocol/legiblemenucontrollerdidrequeststoppingsubtitlecaptionpreview(__)~0f2f0a.md)

## Relationships

### Inherits From

- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Configuring a delegate

- [`delegate`](delegate-swift.property.md)
