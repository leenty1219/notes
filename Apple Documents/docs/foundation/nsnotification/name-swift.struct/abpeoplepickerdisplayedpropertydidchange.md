---
title: "ABPeoplePickerDisplayedPropertyDidChange"
path: /documentation/foundation/nsnotification/name-swift.struct/abpeoplepickerdisplayedpropertydidchange
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/abpeoplepickerdisplayedpropertydidchange
kind: property
module: Foundation
platforms: "macOS 10.3+"
---

# ABPeoplePickerDisplayedPropertyDidChange

*Type Property*

Posted when the displayed property in the record list is changed.

**Availability:** macOS 10.3+

```swift
static let ABPeoplePickerDisplayedPropertyDidChange: NSNotification.Name
```

## Discussion

The system posts this notification on the main actor.

## See Also

### AddressBook

- [`abDatabaseChanged`](abdatabasechanged.md) — Posted when this process has changed the Address Book database.
- [`abDatabaseChangedExternally`](abdatabasechangedexternally.md) — Posted when a process other than the current one has changed the Address Book database.
- [`ABPeoplePickerGroupSelectionDidChange`](abpeoplepickergroupselectiondidchange.md) — Posted when the selection in the group list is changed.
- [`ABPeoplePickerNameSelectionDidChange`](abpeoplepickernameselectiondidchange.md) — Posted when the selection in the name list is changed.
- [`ABPeoplePickerValueSelectionDidChange`](abpeoplepickervalueselectiondidchange.md) — Posted when the selection in a multivalue property is changed.
