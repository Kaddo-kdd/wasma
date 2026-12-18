# Provisional Homebrew formula prepared under AN-080.
# Target tap repository (not created or published yet): Kaddo-kdd/homebrew-tap
# Future command: brew install kaddo-kdd/tap/wasma
# Consumes prebuilt macOS ARM64 portable tarball without compiling from source.

class Wasma < Formula
  desc "Agent-native WebAssembly runtime and CLI toolchain"
  homepage "https://wasma.org"
  version "0.1.0"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/Kaddo-kdd/wasma/releases/download/v0.1.0/wasma-v0.1.0-aarch64-apple-darwin.tar.gz"
      # Placeholder SHA-256 — MUST be populated from signed SHA256SUMS after AN-076.
      sha256 "0000000000000000000000000000000000000000000000000000000000000000"
    end
  end

  def install
    bin.install "wasma"
    doc.install "LICENSE", "README.md"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/wasma --version")
  end
end
