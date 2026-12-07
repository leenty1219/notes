---
title: "lookupInfos(withEmails:)"
path: /documentation/cloudkit/ckuseridentity/lookupinfo-swift.class/lookupinfos(withemails:)
url: https://developer.apple.com/documentation/cloudkit/ckuseridentity/lookupinfo-swift.class/lookupinfos(withemails:)
kind: method
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# lookupInfos(withEmails:)

*Type Method*

Returns an array of lookup infos for the specified email addresses.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class func lookupInfos(withEmails emails: [String]) -> [CKUserIdentity.LookupInfo]
```

## Parameters

- `emails`: The email addresses for looking up the user identities.

## Discussion

Use the values that this method returns in an [`CKDiscoverUserIdentitiesOperation`](../../ckdiscoveruseridentitiesoperation.md) operation or an  [`CKFetchShareParticipantsOperation`](../../ckfetchshareparticipantsoperation.md) operation to retrieve the corresponding user identities.

## See Also

### Creating Multiple Lookup Infos

- [`lookupInfos(withPhoneNumbers:)`](lookupinfos(withphonenumbers_)~1e0d84.md) — Returns an array of lookup infos for the specified phone numbers.
- [`lookupInfos(with:)`](lookupinfos(with_)~36c566.md) — Returns an array of lookup infos for the specified user record IDs.
