---
title: "init(stringValue:)"
path: /documentation/contacts/cnphonenumber/init(stringvalue:)
url: https://developer.apple.com/documentation/contacts/cnphonenumber/init(stringvalue:)
kind: init
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# init(stringValue:)

*Initializer*

Returns a new phone number object initialized with the specified phone number string.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
init(stringValue string: String)
```

## Parameters

- `string`: A string value with which to initializes the phone number object.

## Return Value

A newly initialized phone number object.

## Discussion

You should initialize this with a phone number string. This method returns `nil` when the value of `string` is `nil`.
