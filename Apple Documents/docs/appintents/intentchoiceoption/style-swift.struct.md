---
title: "IntentChoiceOption.Style"
path: /documentation/appintents/intentchoiceoption/style-swift.struct
url: https://developer.apple.com/documentation/appintents/intentchoiceoption/style-swift.struct
kind: struct
module: App Intents
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# IntentChoiceOption.Style

*Structure*

Defines the visual style and semantic meaning of an [`IntentChoiceOption`](../intentchoiceoption.md).

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct Style
```

## Overview

The system uses the style to render the option appropriately in the user interface.

## Topics

### Type Properties

- [`cancel`](style-swift.struct/cancel.md) — Apply a style that indicates the option cancels the operation and leaves things unchanged.
- [`default`](style-swift.struct/default.md) — Apply the default style to the option’s button.
- [`destructive`](style-swift.struct/destructive.md) — Apply a style that indicates the option might change or delete data.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
