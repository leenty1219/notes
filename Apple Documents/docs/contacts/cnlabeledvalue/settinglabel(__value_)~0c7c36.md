---
title: "settingLabel(_:value:)"
path: /documentation/contacts/cnlabeledvalue/settinglabel(_:value:)
url: https://developer.apple.com/documentation/contacts/cnlabeledvalue/settinglabel(_:value:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# settingLabel(_:value:)

*Instance Method*

Returns a labeled value object with the specified label and value with the existing identifier.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
func settingLabel(_ label: String?, value: ValueType) -> Self
```

## Parameters

- `label`: The label of the copied labeled value object, or `nil` if the contact property value doesn’t have a label.
- `value`: The copied labeled value object. For valid values, see [`CNContact`](../cncontact.md) properties that are arrays of labeled value objects.

## Return Value

A labeled value object with the existing identifier.

## See Also

### Setting labels and values

- [`settingLabel(_:)`](settinglabel(__)~e42b8f.md) — Returns a labeled value object with an existing value and identifier.
- [`settingValue(_:)`](settingvalue(__)~cd7dd6.md) — Returns a new value for an existing label and identifier.
