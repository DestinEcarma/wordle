import gymnasium as gym
import numpy as np
from gymnasium import spaces
from .wordle import Game


class WordleGymEnv(gym.Env):
    metadata = {"render_modes": []}

    def __init__(self, words_path="../crates/game/src/answers.txt"):
        super().__init__()

        with open(words_path, "r") as f:
            self.words = [
                line.strip().upper() for line in f.readlines() if len(line.strip()) == 5
            ]

        self.action_space = spaces.Discrete(len(self.words))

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

        self.game = Game(answers_path=words_path)

    def reset(self, *, seed=None, options=None):
        super().reset(seed=seed)
        obs = self.game.reset()

        obs = {
            "board_colors": np.array(obs[0], dtype=np.int32).reshape(6, 5),
            "board_letters": np.array(obs[1], dtype=np.int32).reshape(6, 5),
            "alphabet": np.array(obs[2], dtype=np.int32).reshape(26),
        }

        return obs, {}

    def step(self, action):
        word = self.words[int(action)]
        obs, reward, terminated, info_str = self.game.guess(word)

        obs = {
            "board_colors": np.array(obs[0], dtype=np.int32).reshape(6, 5),
            "board_letters": np.array(obs[1], dtype=np.int32).reshape(6, 5),
            "alphabet": np.array(obs[2], dtype=np.int32).reshape(26),
        }

        info = {"msg": info_str}
        truncated = False

        return obs, float(reward), bool(terminated), bool(truncated), info
