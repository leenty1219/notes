---
title: "init(userIdentityLookupInfos:)"
path: /documentation/cloudkit/ckfetchshareparticipantsoperation/init(useridentitylookupinfos:)
url: https://developer.apple.com/documentation/cloudkit/ckfetchshareparticipantsoperation/init(useridentitylookupinfos:)
kind: init
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# init(userIdentityLookupInfos:)

*Initializer*

Creates an operation for generating share participants from the specified user data.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
convenience init(userIdentityLookupInfos: [CKUserIdentity.LookupInfo])
```

## Parameters

- `userIdentityLookupInfos`: The user data for the participants. If you specify `nil`, you must assign a value to the [`userIdentityLookupInfos`](useridentitylookupinfos.md) property before you execute this operation.

## Discussion

After you create the operation, assign a handler to the [`fetchShareParticipantsCompletionBlock`](fetchshareparticipantscompletionblock.md) property to process the results.

## See Also

### Creating an Operation

- [`init()`](init().md) — Creates an empty operation.
