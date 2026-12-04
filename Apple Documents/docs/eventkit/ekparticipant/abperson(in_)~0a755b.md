---
title: "abPerson(in:)"
path: /documentation/eventkit/ekparticipant/abperson(in:)
url: https://developer.apple.com/documentation/eventkit/ekparticipant/abperson(in:)
kind: method
module: EventKit
platforms: "macOS 10.8+ (deprecated 10.11)"
---

# abPerson(in:)

*Instance Method*

Returns the address book record that represents the participant.

**Availability:** macOS 10.8+ (deprecated 10.11)

```swift
func abPerson(in addressBook: ABAddressBook) -> ABPerson?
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
>  This instance method is only available in macOS. For iOS, see the [`abRecord(with:)`](abrecord(with_)~c2fcca.md) instance method.

## See Also

### Finding Participant Address Book Records

- [`abRecord(with:)`](abrecord(with_)~c2fcca.md) — Returns the address book record that represents the participant.
- [`ABAddressBook`](../abaddressbook.md) — A reference to an ABAddressBook object. *(deprecated)*
- [`ABRecord`](../abrecord.md) — A reference to an ABRecord object or any of its derivedopaque types. *(deprecated)*
