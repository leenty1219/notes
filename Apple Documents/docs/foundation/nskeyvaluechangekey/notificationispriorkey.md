---
title: "notificationIsPriorKey"
path: /documentation/foundation/nskeyvaluechangekey/notificationispriorkey
url: https://developer.apple.com/documentation/foundation/nskeyvaluechangekey/notificationispriorkey
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# notificationIsPriorKey

*Type Property*

If the [`prior`](../nskeyvalueobservingoptions/prior.md) option was specified when the observer was registered this notification is sent prior to a change.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let notificationIsPriorKey: NSKeyValueChangeKey
```

## Discussion

The change dictionary contains an [`notificationIsPriorKey`](notificationispriorkey.md) entry whose value is an `NSNumber` object that contains the Boolean value [`true`](../../swift/true.md).

## See Also

### Type Properties

- [`indexesKey`](indexeskey.md) — If the value of the [`kindKey`](kindkey.md) entry is [`NSKeyValueChange.insertion`](../nskeyvaluechange/insertion.md), [`NSKeyValueChange.removal`](../nskeyvaluechange/removal.md), or [`NSKeyValueChange.replacement`](../nskeyvaluechange/...
- [`kindKey`](kindkey.md) — An `NSNumber` object that contains a value corresponding to one of the [`NSKeyValueChange`](../nskeyvaluechange.md) enums, indicating what sort of change has occurred.
- [`newKey`](newkey.md) — If the value of the [`kindKey`](kindkey.md) entry is [`NSKeyValueChange.setting`](../nskeyvaluechange/setting.md), and [`new`](../nskeyvalueobservingoptions/new.md) was specified when the observer was registered, the value of this key is...
- [`oldKey`](oldkey.md) — If the value of the [`kindKey`](kindkey.md) entry is [`NSKeyValueChange.setting`](../nskeyvaluechange/setting.md), and [`old`](../nskeyvalueobservingoptions/old.md) was specified when the observer was registered, the value of this key is...
