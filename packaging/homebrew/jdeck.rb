cask "jdeck" do
  version "1.0.0"
  sha256 :no_check

  url "https://github.com/ruY9527/JDeck/releases/download/v#{version}/JDeck_#{version}_universal.dmg"
  name "JDeck"
  desc "Cross-platform Java, Maven and Gradle environment manager"
  homepage "https://github.com/ruY9527/JDeck"

  app "JDeck.app"

  zap trash: [
    "~/.jdeck",
  ]
end
