---
title: "longCharacterIsMember(_:)"
path: /documentation/foundation/nscharacterset/longcharacterismember(_:)
url: https://developer.apple.com/documentation/foundation/nscharacterset/longcharacterismember(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# longCharacterIsMember(_:)

*Instance Method*

Returns a Boolean value that indicates whether a given long character is a member of the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func longCharacterIsMember(_ theLongChar: UTF32Char) -> Bool
```

## Parameters

- `theLongChar`: A UTF32 character.

## Return Value

[`true`](../../swift/true.md) if `theLongChar` is in the receiver, otherwise [`false`](../../swift/false.md).

## Discussion

This method supports the specification of 32-bit characters.

## See Also

### Testing Set Membership

- [`characterIsMember(_:)`](characterismember(__)~fa78d8.md) — Returns a Boolean value that indicates whether a given character is in the receiver.
- [`hasMemberInPlane(_:)`](hasmemberinplane(__)~c7d754.md) — Returns a Boolean value that indicates whether the receiver has at least one member in a given character plane.
- [`isSuperset(of:)`](issuperset(of_)~7a36f8.md) — Returns a Boolean value that indicates whether the receiver is a superset of another given character set.
