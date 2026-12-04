---
title: "localizedString(forService:)"
path: /documentation/contacts/cninstantmessageaddress/localizedstring(forservice:)
url: https://developer.apple.com/documentation/contacts/cninstantmessageaddress/localizedstring(forservice:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# localizedString(forService:)

*Type Method*

Returns a string containing the localized name of the specified service.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class func localizedString(forService service: String) -> String
```

## Parameters

- `service`: The service name whose localized name is being returned. Specify a key name such as [`CNInstantMessageServiceSkype`](../cninstantmessageserviceskype.md).

## Return Value

A string containing the localized name of service.

## See Also

### Getting Localized Service Names

- [`CNInstantMessageServiceAIM`](../cninstantmessageserviceaim.md) — Instant message service for AIM.
- [`CNInstantMessageServiceFacebook`](../cninstantmessageservicefacebook.md) — Instant message service for Facebook.
- [`CNInstantMessageServiceGaduGadu`](../cninstantmessageservicegadugadu.md) — Instant message service for Gadu Gadu.
- [`CNInstantMessageServiceGoogleTalk`](../cninstantmessageservicegoogletalk.md) — Instant message service for Google Talk.
- [`CNInstantMessageServiceICQ`](../cninstantmessageserviceicq.md) — Instant message service for ICQ.
- [`CNInstantMessageServiceJabber`](../cninstantmessageservicejabber.md) — Instant message service for Jabber.
- [`CNInstantMessageServiceMSN`](../cninstantmessageservicemsn.md) — Instant message service for MSN.
- [`CNInstantMessageServiceQQ`](../cninstantmessageserviceqq.md) — Instant message service for QQ.
- [`CNInstantMessageServiceSkype`](../cninstantmessageserviceskype.md) — Instant message service for Skype.
- [`CNInstantMessageServiceYahoo`](../cninstantmessageserviceyahoo.md) — Instant message service for Yahoo.
