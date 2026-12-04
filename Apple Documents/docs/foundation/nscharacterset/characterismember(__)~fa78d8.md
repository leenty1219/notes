---
title: "characterIsMember(_:)"
path: /documentation/foundation/nscharacterset/characterismember(_:)
url: https://developer.apple.com/documentation/foundation/nscharacterset/characterismember(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# characterIsMember(_:)

*Instance Method*

Returns a Boolean value that indicates whether a given character is in the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func characterIsMember(_ aCharacter: unichar) -> Bool
```

## Parameters

- `aCharacter`: The character to test for membership of the receiver.

## Return Value

[`true`](../../swift/true.md) if `aCharacter` is in the receiving character set, otherwise [`false`](../../swift/false.md).

## See Also

### Testing Set Membership

- [`hasMemberInPlane(_:)`](hasmemberinplane(__)~c7d754.md) — Returns a Boolean value that indicates whether the receiver has at least one member in a given character plane.
- [`isSuperset(of:)`](issuperset(of_)~7a36f8.md) — Returns a Boolean value that indicates whether the receiver is a superset of another given character set.
- [`longCharacterIsMember(_:)`](longcharacterismember(__)~d028fe.md) — Returns a Boolean value that indicates whether a given long character is a member of the receiver.
