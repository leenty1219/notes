---
title: "init(UIOffset:)"
path: /documentation/foundation/nsvalue/init(uioffset:)
url: https://developer.apple.com/documentation/foundation/nsvalue/init(uioffset:)
kind: init
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(UIOffset:)

*Initializer*

Creates a new value object containing the specified UIKit offset structure.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(UIOffset insets: UIOffset)
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS*

```swift
init(uiOffset insets: UIOffset)
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS*

## Parameters

- `insets`: The value for the new object.

## Return Value

A new value object that contains the offset information.

## See Also

### Related Documentation

- [`UIOffset`](../../uikit/uioffset.md) — A structure that specifies an amount to offset a position.

### Working with UIKit Geometry Values

- [`init(UIEdgeInsets:)`](init(uiedgeinsets_)~833a20.md) — Creates a new value object containing the specified UIKit edge insets structure.
- [`uiEdgeInsetsValue`](uiedgeinsetsvalue.md) — Returns the UIKit edge insets structure representation of the value.
- [`uiOffsetValue`](uioffsetvalue.md) — Returns the UIKit offset structure representation of the value.
