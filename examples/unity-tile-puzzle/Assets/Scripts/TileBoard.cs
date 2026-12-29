namespace TilePuzzle.Board
{
    public sealed class TileBoard
    {
        public int Moves { get; private set; }

        public bool TrySlide(int fromIndex, int toIndex)
        {
            if (fromIndex == toIndex)
            {
                return false;
            }
            Moves++;
            return true;
        }
    }
}
