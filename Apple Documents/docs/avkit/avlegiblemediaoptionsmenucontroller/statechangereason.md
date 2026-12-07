---
title: "AVLegibleMediaOptionsMenuController.StateChangeReason"
path: /documentation/avkit/avlegiblemediaoptionsmenucontroller/statechangereason
url: https://developer.apple.com/documentation/avkit/avlegiblemediaoptionsmenucontroller/statechangereason
kind: enum
module: AVKit
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+"
---

# AVLegibleMediaOptionsMenuController.StateChangeReason

*Enumeration*

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, visionOS 26.4+

```swift
enum StateChangeReason
```

## Overview

```
		An enum set, describing the different reasons for changing the menu state.
```

```
		Describes a non specified menu state change reason.
```

```
		Describes a menu state change reason due language mismatch.
```

## Topics

### Creating a reason

- [`init(rawValue:)`](statechangereason/init(rawvalue_)~856649.md)

### Reasons

- [`AVLegibleMediaOptionsMenuController.StateChangeReason.none`](statechangereason/none.md)
- [`AVLegibleMediaOptionsMenuController.StateChangeReason.languageMismatch`](statechangereason/languagemismatch.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Managing the menu

- [`menu(contents:)`](menu(contents_)~024e36.md)
- [`menuState`](menustate.md)
- [`AVLegibleMediaOptionsMenuController.MenuContents`](menucontents.md)
- [`AVLegibleMediaOptionsMenuState`](../avlegiblemediaoptionsmenustate.md)
