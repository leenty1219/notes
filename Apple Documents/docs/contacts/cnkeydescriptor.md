---
title: "CNKeyDescriptor"
path: /documentation/contacts/cnkeydescriptor
url: https://developer.apple.com/documentation/contacts/cnkeydescriptor
kind: protocol
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNKeyDescriptor

*Protocol*

This protocol is reserved for Contacts framework usage.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
protocol CNKeyDescriptor : NSCopying, NSSecureCoding, NSObjectProtocol
```

## Relationships

### Inherits From

- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Creating a Fetch Request

- [`init(keysToFetch:)`](cncontactfetchrequest/init(keystofetch_)~5a6a88.md) — Creates a fetch request for the specified keys.
