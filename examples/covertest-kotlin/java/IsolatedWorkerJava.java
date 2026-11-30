import java.lang.reflect.InvocationTargetException;
import java.net.URL;
import java.net.URLClassLoader;
import java.nio.file.Path;

public final class IsolatedWorkerJava {
    public static void main(String[] args) throws Throwable {
        URL[] urls = {Path.of(args[0]).toUri().toURL()};
        ClassLoader parent = ClassLoader.getPlatformClassLoader();
        try (URLClassLoader bindings = new URLClassLoader(urls, parent);
             URLClassLoader other = new URLClassLoader(urls, parent)) {
            Class<?> fixture = Class.forName("io.prebindgen.covertest.IsolatedWorkerKt", true, bindings);
            if (fixture.getClassLoader() != bindings) {
                throw new AssertionError("fixture must be defined by the isolated loader");
            }
            try {
                fixture.getMethod("checkIsolatedWorker", ClassLoader.class).invoke(null, other);
            } catch (InvocationTargetException error) {
                throw error.getCause();
            }
        }
    }
}
