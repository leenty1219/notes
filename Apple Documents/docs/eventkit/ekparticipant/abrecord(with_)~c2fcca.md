---
title: "abRecord(with:)"
path: /documentation/eventkit/ekparticipant/abrecord(with:)
url: https://developer.apple.com/documentation/eventkit/ekparticipant/abrecord(with:)
kind: method
module: EventKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+"
---

# abRecord(with:)

*Instance Method*

Returns the address book record that represents the participant.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+

```swift
func abRecord(with addressBook: ABAddressBook) -> ABRecord?
```

## Parameters

- `addressBook`: The address book to search.

## Return Value

The address book record for the participant, or `nil` if the record is not found.

## Discussion

This method searches for a record match based on the participant’s email address.

### Special Considerations

> **Note**
>
>  This instance method is only available on iOS. For macOS, see the [`abPerson(in:)`](abperson(in_)~0a755b.md) instance method.

## See Also

### Finding Participant Address Book Records

- [`abPerson(in:)`](abperson(in_)~0a755b.md) — Returns the address book record that represents the participant. *(deprecated)*
- [`ABAddressBook`](../abaddressbook.md) — A reference to an ABAddressBook object. *(deprecated)*
- [`ABRecord`](../abrecord.md) — A reference to an ABRecord object or any of its derivedopaque types. *(deprecated)*
