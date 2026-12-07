---
title: "CLLocationButtonLabel"
path: /documentation/corelocationui/cllocationbuttonlabel
url: https://developer.apple.com/documentation/corelocationui/cllocationbuttonlabel
kind: enum
module: CoreLocationUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+"
---

# CLLocationButtonLabel

*Enumeration*

Constants that specify the text of the button label.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+

```swift
enum CLLocationButtonLabel
```

## Topics

### Customizing label styles

- [`CLLocationButtonLabel.none`](cllocationbuttonlabel/none.md) — A style that doesn’t display a text label.
- [`CLLocationButtonLabel.currentLocation`](cllocationbuttonlabel/currentlocation.md) — A button label with the text *Current Location*.
- [`CLLocationButtonLabel.sendCurrentLocation`](cllocationbuttonlabel/sendcurrentlocation.md) — A button label with the text *Send Current Location*.
- [`CLLocationButtonLabel.sendMyCurrentLocation`](cllocationbuttonlabel/sendmycurrentlocation.md) — A button label with the text *Send My Current Location*.
- [`CLLocationButtonLabel.shareCurrentLocation`](cllocationbuttonlabel/sharecurrentlocation.md) — A button label with the text *Share Current Location*.
- [`CLLocationButtonLabel.shareMyCurrentLocation`](cllocationbuttonlabel/sharemycurrentlocation.md) — A button label with the text *Share My Current Location*.

### Initializers

- [`init(rawValue:)`](cllocationbuttonlabel/init(rawvalue_)~856649.md)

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

- [`CLLocationButtonIcon`](cllocationbuttonicon.md) — Constants that specify styles for the location arrow icon on the button.
