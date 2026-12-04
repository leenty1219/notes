---
title: "newKey"
path: /documentation/foundation/nskeyvaluechangekey/newkey
url: https://developer.apple.com/documentation/foundation/nskeyvaluechangekey/newkey
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# newKey

*Type Property*

If the value of the [`kindKey`](kindkey.md) entry is [`NSKeyValueChange.setting`](../nskeyvaluechange/setting.md), and [`new`](../nskeyvalueobservingoptions/new.md) was specified when the observer was registered, the value of this key is the new value for the attribute.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let newKey: NSKeyValueChangeKey
```

## Discussion

For [`NSKeyValueChange.insertion`](../nskeyvaluechange/insertion.md) or [`NSKeyValueChange.replacement`](../nskeyvaluechange/replacement.md), if [`new`](../nskeyvalueobservingoptions/new.md) was specified when the observer was registered, the value for this key is an `NSArray` instance that contains the objects that have been inserted or replaced other objects, respectively.

## See Also

### Type Properties

- [`indexesKey`](indexeskey.md) — If the value of the [`kindKey`](kindkey.md) entry is [`NSKeyValueChange.insertion`](../nskeyvaluechange/insertion.md), [`NSKeyValueChange.removal`](../nskeyvaluechange/removal.md), or [`NSKeyValueChange.replacement`](../nskeyvaluechange/...
- [`kindKey`](kindkey.md) — An `NSNumber` object that contains a value corresponding to one of the [`NSKeyValueChange`](../nskeyvaluechange.md) enums, indicating what sort of change has occurred.
- [`notificationIsPriorKey`](notificationispriorkey.md) — If the [`prior`](../nskeyvalueobservingoptions/prior.md) option was specified when the observer was registered this notification is sent prior to a change.
- [`oldKey`](oldkey.md) — If the value of the [`kindKey`](kindkey.md) entry is [`NSKeyValueChange.setting`](../nskeyvaluechange/setting.md), and [`old`](../nskeyvalueobservingoptions/old.md) was specified when the observer was registered, the value of this key is...
