---
title: "localizedString(forKey:)"
path: /documentation/contacts/cnsocialprofile/localizedstring(forkey:)
url: https://developer.apple.com/documentation/contacts/cnsocialprofile/localizedstring(forkey:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# localizedString(forKey:)

*Type Method*

Returns the localized name of the property for the specified key.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class func localizedString(forKey key: String) -> String
```

## Parameters

- `key`: Key for which to get the localized property name. Specify a key name such as [`CNSocialProfileUsernameKey`](../cnsocialprofileusernamekey.md).

## Return Value

The localized name of the property.

## See Also

### Getting Localized User Profile Information

- [`CNSocialProfileUsernameKey`](../cnsocialprofileusernamekey.md) — The social profile user name.
- [`CNSocialProfileServiceKey`](../cnsocialprofileservicekey.md) — The social profile service.
- [`CNSocialProfileURLStringKey`](../cnsocialprofileurlstringkey.md) — The social profile URL.
- [`CNSocialProfileUserIdentifierKey`](../cnsocialprofileuseridentifierkey.md) — The social profile user identifier.
