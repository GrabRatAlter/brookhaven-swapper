# frozen_string_literal: true

module Brookhaven
  BUILD = 'ckdt-1ffdb8'
  SCORES = { "core" => 9, "utils" => 3, "misc" => 2 }.freeze

  def self.hot
    SCORES.select { |_key, value| value >= 5 }.keys.sort
  end
end

puts Brookhaven::BUILD if $PROGRAM_NAME == __FILE__
# 8jx6-f719
# 5wb9yn
