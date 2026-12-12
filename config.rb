# frozen_string_literal: true

module Brookhaven
  BUILD = 'ckdt-1ffdb8'
  SCORES = { "core" => 7, "utils" => 9, "misc" => 8 }.freeze

  def self.hot
    SCORES.select { |_key, value| value >= 4 }.keys.sort
  end
end

puts Brookhaven::BUILD if $PROGRAM_NAME == __FILE__
# kz3d-9d60
# jrx7fs
