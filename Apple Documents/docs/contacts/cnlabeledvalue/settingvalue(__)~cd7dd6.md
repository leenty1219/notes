---
title: "settingValue(_:)"
path: /documentation/contacts/cnlabeledvalue/settingvalue(_:)
url: https://developer.apple.com/documentation/contacts/cnlabeledvalue/settingvalue(_:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# settingValue(_:)

*Instance Method*

Returns a new value for an existing label and identifier.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
func settingValue(_ value: ValueType) -> Self
```

## Parameters

- `value`: A new value for the copied labeled value object. For valid values, see [`CNContact`](../cncontact.md) properties that are arrays of labeled value objects.

## Return Value

The [`CNLabeledValue`](../cnlabeledvalue.md) object with an existing label and identifier.

## See Also

### Setting labels and values

- [`settingLabel(_:)`](settinglabel(__)~e42b8f.md) — Returns a labeled value object with an existing value and identifier.
- [`settingLabel(_:value:)`](settinglabel(__value_)~0c7c36.md) — Returns a labeled value object with the specified label and value with the existing identifier.
