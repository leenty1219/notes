---
title: "contactRelationWithName:"
path: /documentation/contacts/cncontactrelation/contactrelationwithname:
url: https://developer.apple.com/documentation/contacts/cncontactrelation/contactrelationwithname:
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# contactRelationWithName:

*Type Method*

Instantiate a class instance with the name of the related contact.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) contactRelationWithName:(NSString *) name;
```

## Parameters

- `name`: Name of the related contact.

## Return Value

Returns a new instance of this class.

## See Also

### Creating a Contact Relation Object

- [`init(name:)`](init(name_)~532708.md) — Creates an object with the name of the related contact.
