package io.prebindgen.covertest.errors

/** Domain-error callback. Called after JNI and handle locks finish. Handle arguments are closed after run; call take() to retain an owner. */
public fun interface StampErrorHandler<out R> { public fun run(message: String, v1: io.prebindgen.covertest.errors.StampError): R }
