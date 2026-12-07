---
title: "init(UIEdgeInsets:)"
path: /documentation/foundation/nsvalue/init(uiedgeinsets:)
url: https://developer.apple.com/documentation/foundation/nsvalue/init(uiedgeinsets:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(UIEdgeInsets:)

*Initializer*

Creates a new value object containing the specified UIKit edge insets structure.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(UIEdgeInsets insets: UIEdgeInsets)
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS*

```swift
init(uiEdgeInsets insets: UIEdgeInsets)
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS*

## Parameters

- `insets`: The value for the new object.

## Return Value

A new value object that contains the edge inset information.

## See Also

### Related Documentation

- [`UIEdgeInsets`](../../uikit/uiedgeinsets.md) — The inset distances for views.

### Working with UIKit Geometry Values

- [`init(UIOffset:)`](init(uioffset_)~fc5659.md) — Creates a new value object containing the specified UIKit offset structure.
- [`uiEdgeInsetsValue`](uiedgeinsetsvalue.md) — Returns the UIKit edge insets structure representation of the value.
- [`uiOffsetValue`](uioffsetvalue.md) — Returns the UIKit offset structure representation of the value.
