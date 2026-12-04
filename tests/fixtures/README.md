# Handbook import regression fixture

`handbook-import.json` is a byte-for-byte copy of `fideslayer/handbook/main.json`
at commit `43ad12f73a66eb869c627c4d838a6406b67b4466` (28 Flows).
SHA-256: `3c59c1c4e00d31c8876635eb975a3d2d4ce523d6466c5e43aea2426d52ead122`.

The HTTP regression test seeds these exact instructions as legacy database records,
then exercises preview, direct import, and approval with a database trigger that
rejects any Flow save. It verifies unchanged records, not a full destination export:
the destination deliberately contains extra resources. No instruction is shortened
and the twenty-visible-line write budget is unchanged. This does not establish that
the document can create new Flows in an empty workspace, nor test a deployed service.
