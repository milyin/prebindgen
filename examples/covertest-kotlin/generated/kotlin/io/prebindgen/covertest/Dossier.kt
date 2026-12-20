package io.prebindgen.covertest

/** Close each handle member explicitly. Copies share the same handle objects. */
public data class Dossier(
    public val note: kotlin.Long,
    public val holder: io.prebindgen.covertest.Holder
)
