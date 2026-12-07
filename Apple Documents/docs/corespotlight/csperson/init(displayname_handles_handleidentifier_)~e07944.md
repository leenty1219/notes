---
title: "init(displayName:handles:handleIdentifier:)"
path: /documentation/corespotlight/csperson/init(displayname:handles:handleidentifier:)
url: https://developer.apple.com/documentation/corespotlight/csperson/init(displayname:handles:handleidentifier:)
kind: init
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# init(displayName:handles:handleIdentifier:)

*Initializer*

Returns a new `CSPerson` object initialized with the specified display name and contact attributes.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
init(displayName: String?, handles: [String], handleIdentifier: String)
```

## Parameters

- `displayName`: The name of the person in a user-displayable string.
- `handles`: An array of contact handles, such as phone number or email address.
- `handleIdentifier`: A property key that specifies a handle type, such as [`CNContactEmailAddressesKey`](../../contacts/cncontactemailaddresseskey.md).

## Return Value

An initialized person object that represents a user’s contact.

## See Also

### Initializing a person object

- [`init(coder:)`](init(coder_)~4dd5ba.md)
