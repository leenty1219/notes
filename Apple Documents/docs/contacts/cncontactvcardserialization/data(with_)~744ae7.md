---
title: "data(with:)"
path: /documentation/contacts/cncontactvcardserialization/data(with:)
url: https://developer.apple.com/documentation/contacts/cncontactvcardserialization/data(with:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# data(with:)

*Type Method*

Returns the vCard representation of the specified contacts.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class func data(with contacts: [CNContact]) throws -> Data
```

## Parameters

- `contacts`: An array of contacts.

## Return Value

An [`NSData`](../../foundation/nsdata.md) object with the vCard representation of the contact.

## Discussion

> **Handling Errors in Swift**
>
> In Swift, this method returns a nonoptional result and is marked with the `throws` keyword to indicate that it throws an error in cases of failure. You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and [About Imported Cocoa Error Parameters](../../swift/about-imported-cocoa-error-parameters.md).
