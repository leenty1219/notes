---
title: "hasMemberInPlane(_:)"
path: /documentation/foundation/nscharacterset/hasmemberinplane(_:)
url: https://developer.apple.com/documentation/foundation/nscharacterset/hasmemberinplane(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# hasMemberInPlane(_:)

*Instance Method*

Returns a Boolean value that indicates whether the receiver has at least one member in a given character plane.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func hasMemberInPlane(_ thePlane: UInt8) -> Bool
```

## Parameters

- `thePlane`: A character plane.

## Return Value

[`true`](../../swift/true.md) if the receiver has at least one member in `thePlane`, otherwise [`false`](../../swift/false.md).

## Discussion

This method makes it easier to find the plane containing the members of the current character set. The Basic Multilingual Plane (BMP) is plane `0`.

## See Also

### Testing Set Membership

- [`characterIsMember(_:)`](characterismember(__)~fa78d8.md) — Returns a Boolean value that indicates whether a given character is in the receiver.
- [`isSuperset(of:)`](issuperset(of_)~7a36f8.md) — Returns a Boolean value that indicates whether the receiver is a superset of another given character set.
- [`longCharacterIsMember(_:)`](longcharacterismember(__)~d028fe.md) — Returns a Boolean value that indicates whether a given long character is a member of the receiver.
