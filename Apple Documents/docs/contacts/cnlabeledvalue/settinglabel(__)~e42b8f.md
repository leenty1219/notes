---
title: "settingLabel(_:)"
path: /documentation/contacts/cnlabeledvalue/settinglabel(_:)
url: https://developer.apple.com/documentation/contacts/cnlabeledvalue/settinglabel(_:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# settingLabel(_:)

*Instance Method*

Returns a labeled value object with an existing value and identifier.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
func settingLabel(_ label: String?) -> Self
```

## Parameters

- `label`: The label of the copied labeled value object, or `nil` if the contact property value doesn’t have a label.

## Return Value

A labeled value object with an existing value and identifier.

## See Also

### Setting labels and values

- [`settingLabel(_:value:)`](settinglabel(__value_)~0c7c36.md) — Returns a labeled value object with the specified label and value with the existing identifier.
- [`settingValue(_:)`](settingvalue(__)~cd7dd6.md) — Returns a new value for an existing label and identifier.
