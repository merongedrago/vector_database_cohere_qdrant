// filepath: /Users/Meron/Desktop/Duke/Spring 2025/Cloud_Computing/meron_gedrago_mini_project_5/build.rs
use std::env;

fn main() {
    // Set the environment variables for the build process
    env::set_var("CC", "clang");
    env::set_var("CXX", "clang++");
    env::set_var("AR", "/usr/local/opt/llvm/bin/llvm-ar");
    env::set_var("RANLIB", "/usr/local/opt/llvm/bin/llvm-ranlib");
    env::set_var("LDFLAGS", "-L/usr/local/opt/llvm/lib");
    env::set_var("CPPFLAGS", "-I/usr/local/opt/llvm/include");
    env::set_var("OPENSSL_DIR", "/usr/local/opt/openssl");
    env::set_var("PKG_CONFIG_PATH", "/usr/local/opt/openssl/lib/pkgconfig");
}