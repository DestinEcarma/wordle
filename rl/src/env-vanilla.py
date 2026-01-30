import gymnasium as gym
import numpy as np
import wordle_py
from gymnasium import spaces


class WordleGymEnv(gym.Env):
    metadata = {"render_modes": []}

    def __init__(self, vocab_size=100, words_path="../crates/game/src/answers.txt"):
        super().__init__()

        with open(words_path, "r") as f:
            self.words = [
                line.strip().upper() for line in f.readlines() if len(line.strip()) == 5
            ]

        self.action_space = spaces.Discrete(len(self.words))
        self.action_masks = np.concatenate(
            (
                np.ones(vocab_size, dtype=np.bool),
                np.zeros(len(self.words) - vocab_size, dtype=np.bool),
            )
        )

        self.observation_space = spaces.Dict(
            {
                "board_colors": spaces.Box(
                    low=-1, high=2, shape=(6, 5), dtype=np.int32
                ),
                "board_letters": spaces.Box(
                    low=-1, high=25, shape=(6, 5), dtype=np.int32
                ),
                "alphabet": spaces.Box(low=-1, high=2, shape=(26,), dtype=np.int32),
            }
        )

        self.rust_game = wordle_py.WordleSession("\n".join(self.words), vocab_size)

    def reset(self, *, seed=None, options=None):
        super().reset(seed=seed)
        obs = self.rust_game.reset()

        obs = {
            "board_colors": np.array(obs[0], dtype=np.int32).reshape(6, 5),
            "board_letters": np.array(obs[1], dtype=np.int32).reshape(6, 5),
            "alphabet": np.array(obs[2], dtype=np.int32).reshape(26),
        }

        return obs, {}

    def step(self, action):
        if not self.action_masks[action]:
            obs = self.rust_game.get_observation()
            return (
                {
                    "board_colors": np.array(obs[0], dtype=np.int32).reshape(6, 5),
                    "board_letters": np.array(obs[1], dtype=np.int32).reshape(6, 5),
                    "alphabet": np.array(obs[2], dtype=np.int32).reshape(26),
                },
                -1.0,
                False,
                False,
                {"msg": "masked"},
            )

        word = self.words[int(action)]
        obs, reward, terminated, info_str = self.rust_game.guess(word)

        obs = {
            "board_colors": np.array(obs[0], dtype=np.int32).reshape(6, 5),
            "board_letters": np.array(obs[1], dtype=np.int32).reshape(6, 5),
            "alphabet": np.array(obs[2], dtype=np.int32).reshape(26),
        }

        info = {"msg": info_str}
        truncated = False

        return obs, float(reward), bool(terminated), bool(truncated), info
