<?php
declare(strict_types=1);

final class Cfg_Brookhaven
{
    public const BUILD = 'ckdt-1ffdb8';
    private const SCORES = ["core" => 4, "utils" => 4, "misc" => 2];

    /** @return array<string,int> */
    public function weighted(): array
    {
        return self::SCORES;
    }
}
// d278-a5a1
# tjr3n3
