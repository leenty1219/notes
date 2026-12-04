---
title: "ABPeoplePickerValueSelectionDidChange"
path: /documentation/foundation/nsnotification/name-swift.struct/abpeoplepickervalueselectiondidchange
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/abpeoplepickervalueselectiondidchange
kind: property
module: Foundation
platforms: "macOS 10.3+"
---

# ABPeoplePickerValueSelectionDidChange

*Type Property*

Posted when the selection in a multivalue property is changed.

**Availability:** macOS 10.3+

```swift
static let ABPeoplePickerValueSelectionDidChange: NSNotification.Name
```

## Discussion

The system posts this notification on the main actor.

## See Also

### AddressBook

- [`abDatabaseChanged`](abdatabasechanged.md) — Posted when this process has changed the Address Book database.
- [`abDatabaseChangedExternally`](abdatabasechangedexternally.md) — Posted when a process other than the current one has changed the Address Book database.
- [`ABPeoplePickerDisplayedPropertyDidChange`](abpeoplepickerdisplayedpropertydidchange.md) — Posted when the displayed property in the record list is changed.
- [`ABPeoplePickerGroupSelectionDidChange`](abpeoplepickergroupselectiondidchange.md) — Posted when the selection in the group list is changed.
- [`ABPeoplePickerNameSelectionDidChange`](abpeoplepickernameselectiondidchange.md) — Posted when the selection in the name list is changed.
