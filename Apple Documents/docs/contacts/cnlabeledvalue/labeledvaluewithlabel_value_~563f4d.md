---
title: "labeledValueWithLabel:value:"
path: /documentation/contacts/cnlabeledvalue/labeledvaluewithlabel:value:
url: https://developer.apple.com/documentation/contacts/cnlabeledvalue/labeledvaluewithlabel:value:
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# labeledValueWithLabel:value:

*Type Method*

Returns a new labeled value identifier.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) labeledValueWithLabel:(NSString *) label value:(ValueType) value;
```

## Parameters

- `label`: A string value for the label of the labeled value object, or `nil` if the value doesn’t have a label.
- `value`: A value for the labeled value object. For valid values, see [`CNContact`](../cncontact.md) properties that are arrays of labeled value objects.

## Return Value

A new labeled value object.

## See Also

### Creating a labeled value

- [`init(label:value:)`](init(label_value_)~f8f363.md) — Returns a new labeled value identifier.
