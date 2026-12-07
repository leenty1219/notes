---
title: "sessionRequiringAuthorization:fullAccuracyPurposeKey:queue:handler:"
path: /documentation/corelocation/clservicesession-2ddhd/sessionrequiringauthorization:fullaccuracypurposekey:queue:handler:
url: https://developer.apple.com/documentation/corelocation/clservicesession-2ddhd/sessionrequiringauthorization:fullaccuracypurposekey:queue:handler:
kind: method
module: Core Location
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# sessionRequiringAuthorization:fullAccuracyPurposeKey:queue:handler:

*Type Method*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```occ
+ (CLServiceSession *) sessionRequiringAuthorization:(CLServiceSessionAuthorizationRequirement) authorizationRequirement fullAccuracyPurposeKey:(NSString *) purposeKey queue:(dispatch_queue_t) queue handler:(void (^)(CLServiceSessionDiagnostic *diagnostic)) handler;
```
