---
title: "isSuperset(of:)"
path: /documentation/foundation/nscharacterset/issuperset(of:)
url: https://developer.apple.com/documentation/foundation/nscharacterset/issuperset(of:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isSuperset(of:)

*Instance Method*

Returns a Boolean value that indicates whether the receiver is a superset of another given character set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func isSuperset(of theOtherSet: CharacterSet) -> Bool
```

## Parameters

- `theOtherSet`: A character set.

## Return Value

[`true`](../../swift/true.md) if the receiver is a superset of `theOtherSet`, otherwise [`false`](../../swift/false.md).

## See Also

### Testing Set Membership

- [`characterIsMember(_:)`](characterismember(__)~fa78d8.md) — Returns a Boolean value that indicates whether a given character is in the receiver.
- [`hasMemberInPlane(_:)`](hasmemberinplane(__)~c7d754.md) — Returns a Boolean value that indicates whether the receiver has at least one member in a given character plane.
- [`longCharacterIsMember(_:)`](longcharacterismember(__)~d028fe.md) — Returns a Boolean value that indicates whether a given long character is a member of the receiver.
