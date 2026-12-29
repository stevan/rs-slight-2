use v5.42;

my @grid;
while (my $line = <STDIN>) {
    chomp $line;
    push @grid, [split //, $line];
}
my ($rows, $cols) = (scalar(@grid), scalar($grid[0]->@*));

sub neighbours ($r, $c) {
    my $n = 0;
    for my $i (-1 .. 1) {
        for my $j (-1 .. 1) {
            next if $i == 0 && $j == 0;
            $n++ if $grid[($r + $i) % $rows][($c + $j) % $cols] eq '#';
        }
    }
    return $n;
}

for my $generation (0 .. 4) {
    say "generation $generation";
    say join('', $_->@*) for @grid;
    my @next;
    for my $r (0 .. $rows - 1) {
        for my $c (0 .. $cols - 1) {
            my $n = neighbours($r, $c);
            $next[$r][$c] = $n == 3 || ($n == 2 && $grid[$r][$c] eq '#') ? '#' : '.';
        }
    }
    @grid = @next;
}
