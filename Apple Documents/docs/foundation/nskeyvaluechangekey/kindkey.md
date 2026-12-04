---
title: "kindKey"
path: /documentation/foundation/nskeyvaluechangekey/kindkey
url: https://developer.apple.com/documentation/foundation/nskeyvaluechangekey/kindkey
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kindKey

*Type Property*

An `NSNumber` object that contains a value corresponding to one of the [`NSKeyValueChange`](../nskeyvaluechange.md) enums, indicating what sort of change has occurred.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let kindKey: NSKeyValueChangeKey
```

## Discussion

A value of [`NSKeyValueChange.setting`](../nskeyvaluechange/setting.md) indicates that the observed object has received a [`setValue(_:forKey:)`](../../objectivec/nsobject-swift.class/setvalue(__forkey_)~d0d7c8.md) message, or that the key-value-coding-compliant set method for the key has been invoked, or that one of the [`willChangeValue(forKey:)`](../../objectivec/nsobject-swift.class/willchangevalue(forkey_)~3170fc.md) or [`didChangeValue(forKey:)`](../../objectivec/nsobject-swift.class/didchangevalue(forkey_)~c8fa6e.md) methods has otherwise been invoked.

A value of [`NSKeyValueChange.insertion`](../nskeyvaluechange/insertion.md), [`NSKeyValueChange.removal`](../nskeyvaluechange/removal.md), or [`NSKeyValueChange.replacement`](../nskeyvaluechange/replacement.md) indicates that mutating messages have been sent a key-value observing compliant collection proxy, or that one of the key-value-coding-compliant collection mutation methods for the key has been invoked, or a collection will change or did change method has been otherwise been invoked.

You can use the [`uintValue`](../nsnumber/uintvalue.md) method on the `NSNumber` object to retrieve the value of the change kind.

## See Also

### Type Properties

- [`indexesKey`](indexeskey.md) — If the value of the [`kindKey`](kindkey.md) entry is [`NSKeyValueChange.insertion`](../nskeyvaluechange/insertion.md), [`NSKeyValueChange.removal`](../nskeyvaluechange/removal.md), or [`NSKeyValueChange.replacement`](../nskeyvaluechange/...
- [`newKey`](newkey.md) — If the value of the [`kindKey`](kindkey.md) entry is [`NSKeyValueChange.setting`](../nskeyvaluechange/setting.md), and [`new`](../nskeyvalueobservingoptions/new.md) was specified when the observer was registered, the value of this key is...
- [`notificationIsPriorKey`](notificationispriorkey.md) — If the [`prior`](../nskeyvalueobservingoptions/prior.md) option was specified when the observer was registered this notification is sent prior to a change.
- [`oldKey`](oldkey.md) — If the value of the [`kindKey`](kindkey.md) entry is [`NSKeyValueChange.setting`](../nskeyvaluechange/setting.md), and [`old`](../nskeyvalueobservingoptions/old.md) was specified when the observer was registered, the value of this key is...
