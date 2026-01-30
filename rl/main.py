import os

from stable_baselines3 import PPO
from stable_baselines3.common.env_util import make_vec_env
from stable_baselines3.common.evaluation import evaluate_policy
from stable_baselines3.common.vec_env import SubprocVecEnv
# from sb3_contrib import MaskablePPO
# from sb3_contrib.common.wrappers import ActionMasker

from src.env import WordleGymEnv


def learn_vocab(
    env_maker,
    model_path="models/ppo.zip",
    total_timesteps=1_000_000,
):
    vec_env = make_vec_env(
        env_maker,
        n_envs=os.cpu_count() or 4,
        vec_env_cls=SubprocVecEnv,
    )

    if os.path.exists(model_path):
        print(f"Loading existing model from {model_path}")
        model = PPO.load(
            model_path,
            env=vec_env,
            device="cpu",
            tensorboard_log="./tb_logs/",
        )
    else:
        print(f"Creating new model at {model_path}")
        model = PPO(
            "MultiInputPolicy",
            vec_env,
            verbose=1,
            n_steps=256,
            batch_size=256,
            ent_coef=1e-3,
            learning_rate=3e-4,
            device="cpu",
            tensorboard_log="./tb_logs/",
        )

    print("Starting training...")
    model.learn(
        total_timesteps,
        reset_num_timesteps=False,
        tb_log_name="wordle_ppo",
    )

    print("Training complete. Saving model...")
    model.save(model_path)

    eval_env = make_vec_env(env_maker, n_envs=1)
    mean_reward, std_reward = evaluate_policy(model, eval_env, n_eval_episodes=100)
    print(f"Eval: mean_reward={mean_reward:.2f}±{std_reward:.2f}")

    return model


def initial():
    def make_env():
        return WordleGymEnv(
            vocab_size=100,
        )

    learn_vocab(
        make_env,
        total_timesteps=5_000_000,
        model_path="models/ppo-100.zip",
    )


if __name__ == "__main__":
    initial()
