---
title: "CLLocationButtonIcon"
path: /documentation/corelocationui/cllocationbuttonicon
url: https://developer.apple.com/documentation/corelocationui/cllocationbuttonicon
kind: enum
module: CoreLocationUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+"
---

# CLLocationButtonIcon

*Enumeration*

Constants that specify styles for the location arrow icon on the button.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+

```swift
enum CLLocationButtonIcon
```

## Topics

### Customizing icon styles

- [`CLLocationButtonIcon.none`](cllocationbuttonicon/none.md) — A style that doesn’t display an icon.
- [`CLLocationButtonIcon.arrowFilled`](cllocationbuttonicon/arrowfilled.md) — A style that displays a filled arrow icon.
- [`CLLocationButtonIcon.arrowOutline`](cllocationbuttonicon/arrowoutline.md) — A style that displays an unfilled, outline arrow icon.

### Initializers

- [`init(rawValue:)`](cllocationbuttonicon/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Button customization

- [`CLLocationButtonLabel`](cllocationbuttonlabel.md) — Constants that specify the text of the button label.
