---
title: "EKParticipant"
path: /documentation/eventkit/ekparticipant
url: https://developer.apple.com/documentation/eventkit/ekparticipant
kind: class
module: EventKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# EKParticipant

*Class*

A class that represents person, group, or room invited to a calendar event.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
class EKParticipant
```

## Overview

Do not create `EKParticipant` objects directly. Instead, use the property attendees on [`EKCalendarItem`](ekcalendaritem.md) to return an array of `EKParticipant` objects.

EventKit cannot add participants to an event nor change participant information. Use the properties in this class to get information about a participant.

A participant can be a person, group, room, or other resource.

## Topics

### Defining Participants

- [`EKParticipantRole`](ekparticipantrole.md) — The participant’s role for an event.
- [`EKParticipantType`](ekparticipanttype.md) — The type of participant.
- [`EKParticipantStatus`](ekparticipantstatus.md) — The participant’s attendance status for an event.
- [`EKParticipantScheduleStatus`](ekparticipantschedulestatus.md) — The participant’s scheduled status.

### Accessing Participant Properties

- [`isCurrentUser`](ekparticipant/iscurrentuser.md) — A Boolean value indicating whether this participant represents the owner of this account.
- [`name`](ekparticipant/name.md) — The participant’s name.
- [`participantRole`](ekparticipant/participantrole.md) — The participant’s role in the event.
- [`participantStatus`](ekparticipant/participantstatus.md) — The participant’s attendance status.
- [`participantType`](ekparticipant/participanttype.md) — The participant’s type.
- [`url`](ekparticipant/url.md) — The URL representing this participant.
- [`contactPredicate`](ekparticipant/contactpredicate.md) — A predicate to use with the Contacts framework to retrieve the corresponding contact instance.

### Finding Participant Address Book Records

- [`abRecord(with:)`](ekparticipant/abrecord(with_)~c2fcca.md) — Returns the address book record that represents the participant.
- [`abPerson(in:)`](ekparticipant/abperson(in_)~0a755b.md) — Returns the address book record that represents the participant. *(deprecated)*
- [`ABAddressBook`](abaddressbook.md) — A reference to an ABAddressBook object. *(deprecated)*
- [`ABRecord`](abrecord.md) — A reference to an ABRecord object or any of its derivedopaque types. *(deprecated)*

## Relationships

### Inherits From

- [`EKObject`](ekobject.md) — An abstract superclass for all EventKit classes that have persistent instances.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Calendars

- [`EKCalendar`](ekcalendar.md) — A class that represents a calendar in EventKit.
