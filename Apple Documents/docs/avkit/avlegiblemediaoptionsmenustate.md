---
title: "AVLegibleMediaOptionsMenuState"
path: /documentation/avkit/avlegiblemediaoptionsmenustate
url: https://developer.apple.com/documentation/avkit/avlegiblemediaoptionsmenustate
kind: struct
module: AVKit
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+"
---

# AVLegibleMediaOptionsMenuState

*Structure*

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+

```swift
struct AVLegibleMediaOptionsMenuState
```

## Overview

A struct describing the state of the legible options menu.

## Topics

### Creating a menu state

- [`init()`](avlegiblemediaoptionsmenustate/init().md)
- [`init(enabled:reason:)`](avlegiblemediaoptionsmenustate/init(enabled_reason_)~cdc201.md)

### Inspecting the state

- [`enabled`](avlegiblemediaoptionsmenustate/enabled.md) — Whether or not the legible options menu is
- [`reason`](avlegiblemediaoptionsmenustate/reason.md) — The reason for changing the menu state

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Media and content selection

- [`AVLegibleMediaOptionsMenuController`](avlegiblemediaoptionsmenucontroller.md)
- [`AVContentSelectionViewController`](avcontentselectionviewcontroller.md) — A view controller for providing additional UI to the multiview experience.
