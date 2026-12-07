---
title: "localizedString(forKey:)"
path: /documentation/contacts/cninstantmessageaddress/localizedstring(forkey:)
url: https://developer.apple.com/documentation/contacts/cninstantmessageaddress/localizedstring(forkey:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# localizedString(forKey:)

*Type Method*

Returns a string containing the localized property name.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class func localizedString(forKey key: String) -> String
```

## Parameters

- `key`: The address property key. Specify [`CNInstantMessageAddressUsernameKey`](../cninstantmessageaddressusernamekey.md) or [`CNInstantMessageAddressServiceKey`](../cninstantmessageaddressservicekey.md).

## Return Value

A string containing the localized property name.

## See Also

### Getting Localized Address Information

- [`CNInstantMessageAddressUsernameKey`](../cninstantmessageaddressusernamekey.md) — Instant message address username key.
- [`CNInstantMessageAddressServiceKey`](../cninstantmessageaddressservicekey.md) — Instant message address service key.
