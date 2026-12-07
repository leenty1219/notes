---
title: "localizedString(forService:)"
path: /documentation/contacts/cnsocialprofile/localizedstring(forservice:)
url: https://developer.apple.com/documentation/contacts/cnsocialprofile/localizedstring(forservice:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# localizedString(forService:)

*Type Method*

Returns the localized name of the specified service.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class func localizedString(forService service: String) -> String
```

## Parameters

- `service`: The service name for which to get the localized name. Specify a key name such as [`CNSocialProfileServiceTwitter`](../cnsocialprofileservicetwitter.md).

## Return Value

The localized name of service.

## See Also

### Getting Localized Service Names

- [`CNSocialProfileServiceFacebook`](../cnsocialprofileservicefacebook.md) — The Facebook social profile service.
- [`CNSocialProfileServiceFlickr`](../cnsocialprofileserviceflickr.md) — The Flickr social profile service.
- [`CNSocialProfileServiceGameCenter`](../cnsocialprofileservicegamecenter.md) — The Game Center social profile service.
- [`CNSocialProfileServiceLinkedIn`](../cnsocialprofileservicelinkedin.md) — The LinkedIn social profile service.
- [`CNSocialProfileServiceMySpace`](../cnsocialprofileservicemyspace.md) — The MySpace social profile service.
- [`CNSocialProfileServiceSinaWeibo`](../cnsocialprofileservicesinaweibo.md) — The Sina Weibo social profile service.
- [`CNSocialProfileServiceTencentWeibo`](../cnsocialprofileservicetencentweibo.md) — The Tencent Weibo social profile service.
- [`CNSocialProfileServiceTwitter`](../cnsocialprofileservicetwitter.md) — The Twitter social profile service.
- [`CNSocialProfileServiceYelp`](../cnsocialprofileserviceyelp.md) — The Yelp social profile service.
