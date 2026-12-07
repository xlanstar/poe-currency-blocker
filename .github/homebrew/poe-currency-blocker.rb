cask "poe-currency-blocker" do
  arch arm: "aarch64", intel: "x86_64"

  version "@VERSION@"
  sha256 arm:   "@SHA256_AARCH64@",
         intel: "@SHA256_X86_64@"

  url "https://github.com/xlanstar/poe-currency-blocker/releases/download/v#{version}/poe-currency-blocker-#{arch}-apple-darwin.dmg"
  name "PoE Currency Blocker"
  desc "Path of Exile crafting click guard"
  homepage "https://github.com/xlanstar/poe-currency-blocker"

  depends_on :macos

  app "PoE Currency Blocker.app"
  binary "#{appdir}/PoE Currency Blocker.app/Contents/MacOS/pcb"
end
