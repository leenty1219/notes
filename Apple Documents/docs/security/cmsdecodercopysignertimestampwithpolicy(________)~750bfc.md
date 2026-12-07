---
title: "CMSDecoderCopySignerTimestampWithPolicy(_:_:_:_:)"
path: /documentation/security/cmsdecodercopysignertimestampwithpolicy(_:_:_:_:)
url: https://developer.apple.com/documentation/security/cmsdecodercopysignertimestampwithpolicy(_:_:_:_:)
kind: func
module: Security
platforms: "macOS 10.10+"
---

# CMSDecoderCopySignerTimestampWithPolicy(_:_:_:_:)

*Function*

Returns the timestamp of a signer of a CMS message using a given policy, if present.

**Availability:** macOS 10.10+

```swift
func CMSDecoderCopySignerTimestampWithPolicy(_ cmsDecoder: CMSDecoder, _ timeStampPolicy: CFTypeRef?, _ signerIndex: Int, _ timestamp: UnsafeMutablePointer<CFAbsoluteTime>) -> OSStatus
```

## Parameters

- `cmsDecoder`: A CMSDecoder reference returned by the [`CMSDecoderCreate(_:)`](cmsdecodercreate(__)~9737a0.md) function.
- `timeStampPolicy`: A timestamp policy. Specify `NULL` (or use the [`CMSDecoderCopySignerTimestamp(_:_:_:)`](cmsdecodercopysignertimestamp(______)~3e5a03.md) function instead) to get the default, which is a policy using [`kSecPolicyAppleTimeStamping`](ksecpolicyappletimestamping.md). See [Policies](policies.md) in [Certificate, Key, and Trust Services](certificate-key-and-trust-services.md) for more about policies.
- `signerIndex`: A number indicating which signer to examine. Signer index numbers start with 0. Use the [`CMSDecoderGetNumSigners(_:_:)`](cmsdecodergetnumsigners(____)~27f802.md) function to determine the total number of signers for a message.
- `timestamp`: The address of an absolute time value where the result should be stored.

## Return Value

A result code. See [Security Framework Result Codes](security-framework-result-codes.md).
